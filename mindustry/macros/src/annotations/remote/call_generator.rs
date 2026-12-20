// port of: Mindustry-160.8/annotations/src/main/java/mindustry/annotations/remote/CallGenerator.java

//! Generates code for writing remote invoke packets on the client and server.
//!
//! Port notes: the packets are `Send` (they cross to the network thread as raw bytes) but their arguments are not
//! (entities are `Rc`): every argument is a `arc_core::rt::thread_owned::ThreadOwned<Option<T>>` of the main thread, filled by `handled()` from the
//! bytes kept by `read`. The packet classes are written in the order of `packet_order.txt` (javac's registration order, the
//! packet IDs): the ones whose remote method is not ported yet are placeholders that keep their bytes, so every other
//! packet keeps the ID of the Java game.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::annotations::annotations::Loc;
use crate::annotations::remote::method_entry::MethodEntry;
use crate::annotations::remote::serializer_resolver::locate;

fn tokens(s: &str) -> TokenStream {
    s.parse().unwrap_or_else(|e| panic!("bad generated tokens `{s}`: {e}"))
}

fn check_string(loc: Loc) -> TokenStream {
    match (loc.is_client(), loc.is_server()) {
        (true, true) => quote! { crate::vars::Vars::net().server() || crate::vars::Vars::net().client() },
        (true, false) => quote! { crate::vars::Vars::net().client() },
        (false, true) => quote! { crate::vars::Vars::net().server() },
        _ => quote! { false },
    }
}

fn ty_string(t: &syn::Type) -> String {
    use quote::ToTokens;
    t.to_token_stream().to_string()
}

/// `generate(ClassSerializer serializer, Seq<MethodEntry> methods)`: the module with `Call` and every packet.
pub fn generate(methods: &[MethodEntry], order: &[&str], imports: &[syn::ItemUse], errors: &mut Vec<String>) -> TokenStream {
    let mut packets = Vec::new();
    let mut call_fns = Vec::new();
    let mut registers = Vec::new();

    for packet_name in order {
        let ident = format_ident!("{}", packet_name);
        registers.push(quote! { register(|| Box::new(#ident::default())); });

        let Some(ent) = methods.iter().find(|m| m.packet_class_name == *packet_name) else {
            // the remote method is not ported yet: keep the packet ID and its bytes
            packets.push(quote! {
                #[derive(Default)]
                pub struct #ident {
                    __data: Vec<u8>,
                }

                impl crate::net::packet::Packet for #ident {
                    fn write(&self, write: &mut arc_core::util::io::writes::Writes) {
                        write.b_all(&self.__data);
                    }
                    fn read_length(&mut self, read: &mut arc_core::util::io::reads::Reads, length: i32) {
                        self.__data = read.b_len(length);
                    }
                    crate::packet_any!();
                }
            });
            continue;
        };

        packets.push(make_packet(ent, errors));
        // `Call` methods
        // write the 'send event to all players' variant: always happens for clients, but only happens if 'all' is enabled on the server method
        if ent.where_.is_client() || ent.target.is_all() {
            call_fns.push(write_call_method(ent, true, false));
        }
        // write the 'send event to one player' variant, which is only applicable on the server
        if ent.where_.is_server() && ent.target.is_one() {
            call_fns.push(write_call_method(ent, false, false));
        }
        // write the forwarded method version
        if ent.where_.is_server() && ent.forward {
            call_fns.push(write_call_method(ent, true, true));
        }
    }

    quote! {
        #(#[allow(unused_imports)] #imports)*

        /// `Call`
        pub struct Call;

        #[allow(clippy::clone_on_copy, clippy::too_many_arguments, unused_variables)]
        impl Call {
            /// `registerPackets()`
            pub fn register_packets() {
                Self::register_packets_with(&mut |prov| crate::net::net::Net::register_packet(prov));
            }

            /// `registerPackets()` through `register` (`Net.registerPacket`; the registry itself while it is created)
            pub fn register_packets_with(register: &mut dyn FnMut(crate::net::net::PacketProv) -> i32) {
                #(#registers)*
            }

            #(#call_fns)*
        }

        #(#packets)*
    }
}

fn arg_ident(name: &str) -> proc_macro2::Ident {
    format_ident!("{}", name)
}

/// The packet class of an entry.
fn make_packet(ent: &MethodEntry, errors: &mut Vec<String>) -> TokenStream {
    let ident = format_ident!("{}", ent.packet_class_name);
    let skip_first = !ent.where_.is_server();

    let mut fields = Vec::new();
    let mut inits = Vec::new();
    let mut writes = Vec::new();
    let mut reads = Vec::new();
    let mut ctor_params: Vec<TokenStream> = Vec::new();
    let mut ctor_inits: Vec<TokenStream> = Vec::new();

    for (i, (name, ty)) in ent.params.iter().enumerate() {
        // first argument is skipped as it is always the player caller
        if skip_first && i == 0 {
            continue;
        }
        let n = arg_ident(name);
        fields.push(quote! { pub #n: arc_core::rt::thread_owned::ThreadOwned<Option<#ty>> });
        inits.push(quote! { #n: arc_core::rt::thread_owned::ThreadOwned::new(None) });
        ctor_params.push(quote! { #n: #ty });
        ctor_inits.push(quote! { #n: arc_core::rt::thread_owned::ThreadOwned::owned_here(Some(#n)) });

        let Some(ser) = locate(&ty_string(ty)) else {
            errors.push(format!("No method to write class type: '{}' (parameter {name} of {})", ty_string(ty), ent.name));
            continue;
        };
        let wexpr = tokens(&ser.write.replace("$w", "write").replace("$v", "v"));
        let rexpr = tokens(&ser.read.replace("$r", "read"));
        // special case: method can be called from anywhere to anywhere
        // thus, only write the player when the SERVER is writing data, since the client is the only one who reads it
        let player_skip = ent.where_ == Loc::both && i == 0;
        let w = quote! { { let v = self.#n.borrow(); let v = v.as_ref().unwrap(); #wexpr; } };
        let r = quote! { { let value: #ty = #rexpr; *self.#n.borrow_mut() = Some(value); } };
        if player_skip {
            writes.push(quote! { if crate::vars::Vars::net().server() #w });
            reads.push(quote! { if crate::vars::Vars::net().client() #r });
        } else {
            writes.push(w);
            reads.push(r);
        }
    }

    let priority = if ent.priority.ordinal() != 1 {
        let p = ent.priority.ordinal();
        quote! { fn get_priority(&self) -> i32 { #p } }
    } else {
        quote! {}
    };

    // the target function and its arguments
    let target: Vec<proc_macro2::Ident> = ent.target_method.iter().map(|s| format_ident!("{}", s)).collect();
    let target_path = quote! { crate::#(#target)::* };
    let all_args: Vec<TokenStream> = ent
        .params
        .iter()
        .enumerate()
        .map(|(i, (name, _))| {
            let n = arg_ident(name);
            if skip_first && i == 0 {
                quote! { player }
            } else {
                quote! { self.#n.borrow().clone().unwrap() }
            }
        })
        .collect();
    let server_args: Vec<TokenStream> = ent
        .params
        .iter()
        .enumerate()
        .map(|(i, (name, ty))| {
            let n = arg_ident(name);
            if i == 0 && ent.where_.is_client() {
                if ty_string(ty).starts_with("Option") { quote! { Some(player.clone()) } } else { quote! { player.clone() } }
            } else {
                quote! { self.#n.borrow().clone().unwrap() }
            }
        })
        .collect();
    let _ = all_args;
    let client_args: Vec<TokenStream> = ent
        .params
        .iter()
        .enumerate()
        .map(|(i, (name, _))| {
            let n = arg_ident(name);
            let _ = i;
            quote! { self.#n.borrow().clone().unwrap() }
        })
        .collect();

    let handle_client = if ent.where_.is_server() {
        quote! {
            fn handle_client(&mut self) {
                #target_path(#(#client_args),*);
            }
        }
    } else {
        quote! {}
    };
    let forward = if ent.forward && ent.where_.is_server() {
        let fwd = format_ident!("{}_forward", ent.name);
        let call_target: Vec<proc_macro2::Ident> = ent.target_method[..ent.target_method.len() - 1].iter().map(|s| format_ident!("{}", s)).collect();
        let _ = call_target;
        quote! { crate::gen_::call::Call::#fwd(con, #(#server_args),*); }
    } else {
        quote! {}
    };
    let handle_server = if ent.where_.is_client() {
        quote! {
            fn handle_server(&mut self, con: &std::sync::Arc<dyn crate::net::net_connection::NetConnection>) {
                let Some(player) = ({ let d = con.data(); if d.kicked { None } else { d.player.clone() } }) else { return };
                #target_path(#(#server_args),*);
                #forward
            }
        }
    } else {
        quote! {}
    };
    // `allow(boolean server)`
    let allow = if !(ent.where_.is_client() && ent.where_.is_server()) {
        if ent.where_.is_client() {
            quote! { fn allow(&self, server: bool) -> bool { server } }
        } else {
            quote! { fn allow(&self, server: bool) -> bool { !server } }
        }
    } else {
        quote! {}
    };

    quote! {
        pub struct #ident {
            __data: Vec<u8>,
            #(#fields,)*
        }

        impl Default for #ident {
            fn default() -> Self {
                #ident { __data: Vec::new(), #(#inits,)* }
            }
        }

        impl #ident {
            /// A packet holding the given arguments (`new XxxCallPacket(); packet.arg = value;`).
            #[allow(clippy::too_many_arguments)]
            pub fn with_values(#(#ctor_params),*) -> Self {
                #ident { __data: Vec::new(), #(#ctor_inits,)* }
            }
        }

        #[allow(clippy::clone_on_copy, unused_variables, unused_mut)]
        impl crate::net::packet::Packet for #ident {
            fn write(&self, write: &mut arc_core::util::io::writes::Writes) {
                #(#writes)*
            }

            fn read_length(&mut self, read: &mut arc_core::util::io::reads::Reads, length: i32) {
                self.__data = read.b_len(length);
            }

            fn handled(&mut self) {
                let mut cursor = arc_core::rt::jio::DataInputStream::new(std::io::Cursor::new(self.__data.clone()));
                let read = &mut arc_core::util::io::reads::Reads::new(&mut cursor);
                #(#reads)*
            }

            #priority
            #handle_client
            #handle_server
            #allow
            crate::packet_any!();
        }
    }
}

/// Creates a specific variant for a method entry.
fn write_call_method(ent: &MethodEntry, to_all: bool, forwarded: bool) -> TokenStream {
    let name = format_ident!("{}{}", ent.name, if forwarded { "_forward" } else if !to_all { "_con" } else { "" });
    let packet = format_ident!("{}", ent.packet_class_name);
    let skip_first = !ent.where_.is_server();

    let mut sig = Vec::new();
    if !to_all {
        sig.push(quote! { player_connection: &dyn crate::net::net_connection::NetConnection });
    }
    if forwarded {
        sig.push(quote! { except_connection: &std::sync::Arc<dyn crate::net::net_connection::NetConnection> });
    }
    let mut sets = Vec::new();
    for (i, (pname, ty)) in ent.params.iter().enumerate() {
        // first argument is skipped as it is always the player caller
        if skip_first && i == 0 {
            continue;
        }
        let n = arg_ident(pname);
        sig.push(quote! { #n: #ty });
        let set = quote! { *packet.#n.borrow_mut() = Some(#n.clone()); };
        if ent.where_ == Loc::both && i == 0 {
            sets.push(quote! { if crate::vars::Vars::net().server() { #set } });
        } else {
            sets.push(set);
        }
    }

    // call local method if applicable, shouldn't happen when forwarding method as that already happens by default
    let mut local = quote! {};
    if !forwarded && ent.local != Loc::none {
        let target: Vec<proc_macro2::Ident> = ent.target_method.iter().map(|s| format_ident!("{}", s)).collect();
        let args: Vec<TokenStream> = ent
            .params
            .iter()
            .enumerate()
            .map(|(i, (pname, ty))| {
                if i == 0 && ent.where_ == Loc::client {
                    if ty_string(ty).starts_with("Option") { quote! { crate::vars::Vars::player_opt() } } else { quote! { crate::vars::Vars::player() } }
                } else {
                    let n = arg_ident(pname);
                    quote! { #n.clone() }
                }
            })
            .collect();
        let call = quote! { crate::#(#target)::*(#(#args),*); };
        local = if ent.local != Loc::both {
            let check = check_string(ent.local);
            quote! { if #check || !crate::vars::Vars::net().active() { #call } }
        } else {
            call
        };
    }

    let reliable = !ent.unreliable;
    let send = if forwarded {
        // forward packet
        if !ent.local.is_client() {
            // if the client doesn't get it called locally, forward it back after validation
            quote! { crate::vars::Vars::net().send(std::sync::Arc::new(packet), #reliable) }
        } else {
            quote! { crate::vars::Vars::net().send_except(except_connection, std::sync::Arc::new(packet), #reliable) }
        }
    } else if to_all {
        // send to all players / to server
        quote! { crate::vars::Vars::net().send(std::sync::Arc::new(packet), #reliable) }
    } else {
        // send to specific client from server
        quote! { player_connection.send(std::sync::Arc::new(packet), #reliable) }
    };

    let check = check_string(ent.where_);
    quote! {
        pub fn #name(#(#sig),*) {
            #local
            // start control flow to check if it's actually client/server so no netcode is called
            if #check {
                let packet = #packet::default();
                #(#sets)*
                #send;
            }
        }
    }
}

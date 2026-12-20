// port of: Mindustry-160.8/annotations/src/main/java/mindustry/annotations/Annotations.java

//! The annotations of Mindustry's code generation, and the enums core uses at runtime (`Loc`, `Variant`,
//! `PacketPriority`).
//!
//! Port notes: a Java annotation `@Name(...)` is the Rust attribute `#[name(...)]` (snake_case; a Rust keyword takes a
//! `_` suffix: `#[struct_]`, `#[final_]`). The generator matches attributes by their last path segment, so they may be
//! written bare on items excluded from compilation (`#[cfg(any())]`: components, structs) or through the inert
//! attribute crate on compiled code. Values are read by [`crate::annotations::util::annotation_proxy_maker`]: a
//! single unnamed argument is `value` (`#[method_priority(-1.0)]`), named ones are `key = value`, a bare flag is
//! `key = true`, enum constants are paths whose last segment is the constant (`targets = Loc::both` or `both`), class
//! lists are arrays of paths (`#[entity_def(value = [Unitc, Mechc], legacy = true)]`).
//!
//! The annotation constants below give each attribute name and its Java defaults.

use arc_core::java_enum;

//region entity interfaces

/// `@Replace`: indicates that a method overrides other methods.
pub const REPLACE: &str = "replace";
/// `@Final`: indicates that a method should be final in all implementing classes.
pub const FINAL: &str = "final_";
/// `@SyncField(boolean value, boolean clamped = false)`: indicates that a field will be interpolated when synced.
/// `value`: if true, the field will be linearly interpolated. If false, it will be interpolated as an angle.
/// `clamped`: if true, the field is clamped to 0-1.
pub const SYNC_FIELD: &str = "sync_field";
/// `@SyncLocal`: indicates that a field will not be read from the server when syncing the local player state.
pub const SYNC_LOCAL: &str = "sync_local";
/// `@NoSync`: indicates that a field should not be synced to clients (but may still be non-transient)
pub const NO_SYNC: &str = "no_sync";
/// `@NoSerialize`: indicates that a field should be synced, but not serialized
pub const NO_SERIALIZE: &str = "no_serialize";
/// `@Import`: indicates that a component field is imported from other components. This means it doesn't actually
/// exist.
pub const IMPORT: &str = "import";
/// `@ReadOnly`: indicates that a component field is read-only.
pub const READ_ONLY: &str = "read_only";
/// `@Component(boolean base = false, boolean genInterface = true)`: indicates multiple inheritance on a component type.
/// `base`: whether to generate a base class for this components. An entity cannot have two base classes, so only one
/// component can have base be true. `genInterface`: whether to generate a proper interface for this component class.
pub const COMPONENT: &str = "component";
/// `@InternalImpl`: indicates that a method is implemented by the annotation processor.
pub const INTERNAL_IMPL: &str = "internal_impl";
/// `@MethodPriority(float value)`: indicates priority of a method in an entity. Methods with higher priority are done
/// last.
pub const METHOD_PRIORITY: &str = "method_priority";
/// `@BaseComponent`: indicates that a component def is present on all entities.
pub const BASE_COMPONENT: &str = "base_component";
/// `@GroupDef(Class[] value, Class[] exclude = {}, boolean collide = false, boolean spatial = false,
/// boolean mapping = false, boolean update = false)`: creates a group that only examines entities that have all the
/// components listed.
pub const GROUP_DEF: &str = "group_def";
/// `@EntityDef(Class[] value, boolean isFinal = true, boolean pooled = false, boolean serialize = true,
/// boolean genio = true, boolean legacy = false, String[] excludeGroups = {})`: indicates an entity definition.
/// `value`: list of component interfaces. `isFinal`: whether the class is final. `pooled`: if true, entities are
/// recycled. `serialize`: whether to serialize (makes the serialize method return this value). If true, this entity is
/// automatically put into save files. If false, no serialization code is generated at all. `genio`: whether to
/// generate IO code. This is for advanced usage only. `legacy`: whether I made a massive mistake by merging two
/// different class branches. `excludeGroups`: groups to exclude.
pub const ENTITY_DEF: &str = "entity_def";
/// `@EntityInterface`: indicates an internal interface for entity components.
pub const ENTITY_INTERFACE: &str = "entity_interface";

//endregion
//region misc. utility

/// `@Load(String value, int length = 1, int[] lengths = {}, String fallback = "error")`: automatically loads block
/// regions annotated with this.
///
/// `value`: the region name to load. Variables can be used: "@" -> block name, "@size" -> block size,
/// "#" "#1" "#2" -> index number, for arrays. `length`: 1D Array length, if applicable. `lengths`: 2D array lengths.
/// `fallback`: fallback string used to replace "@" (the block name) if the region isn't found.
pub const LOAD: &str = "load";
/// `@RegisterStatement(String value)`: registers a statement for auto serialization.
pub const REGISTER_STATEMENT: &str = "register_statement";
/// `@StyleDefaults`
pub const STYLE_DEFAULTS: &str = "style_defaults";
/// `@CallSuper`: indicates that a method should always call its super version.
pub const CALL_SUPER: &str = "call_super";
/// `@OverrideCallSuper`: annotation that allows overriding CallSuper annotation. To be used on method that overrides
/// method with CallSuper annotation from parent class.
pub const OVERRIDE_CALL_SUPER: &str = "override_call_super";

//endregion
//region struct

/// `@Struct`: marks a class as a special value type struct. Class name must end in 'Struct'.
pub const STRUCT: &str = "struct_";
/// `@StructField(int value)`: marks a field of a struct. Optional. `value`: size of a struct field in bits. Not valid
/// on booleans or floating point numbers.
pub const STRUCT_FIELD: &str = "struct_field";

//endregion
//region remote

java_enum! {
    pub enum PacketPriority {
        /// Does not get handled unless client is connected.
        low,
        /// Gets put in a queue and processed if not connected.
        normal,
        /// Gets handled immediately, regardless of connection status.
        high,
    }
}

java_enum! {
    /// A set of two booleans, one specifying server and one specifying client.
    pub enum Loc {
        /// Server only.
        server,
        /// Client only.
        client,
        /// Both server and client.
        both,
        /// Neither server nor client.
        none,
    }
}

impl Loc {
    /// `isServer`
    pub fn is_server(self) -> bool {
        matches!(self, Loc::server | Loc::both)
    }

    /// `isClient`
    pub fn is_client(self) -> bool {
        matches!(self, Loc::client | Loc::both)
    }
}

java_enum! {
    pub enum Variant {
        /// Method can only be invoked targeting one player.
        one,
        /// Method can only be invoked targeting all players.
        all,
        /// Method targets both one player and all players.
        both,
    }
}

impl Variant {
    /// `isOne`
    pub fn is_one(self) -> bool {
        matches!(self, Variant::one | Variant::both)
    }

    /// `isAll`
    pub fn is_all(self) -> bool {
        matches!(self, Variant::all | Variant::both)
    }
}

/// `@Remote(Loc targets = Loc.server, Variant variants = Variant.all, Loc called = Loc.none, boolean forward = false,
/// boolean unreliable = false, PacketPriority priority = PacketPriority.normal)`: marks a method as invokable remotely
/// across a server/client connection.
///
/// `targets`: specifies the locations from which this method can cause remote invocations (This -> Remote) [Default:
/// Server -> Client]. `variants`: specifies which methods are generated. Only affects server-to-client methods
/// (Server -> Client(s)) [Default: Server -> Client & Server -> All Clients]. `called`: the locations where this
/// method is called locally, when invoked locally (This -> This) [Default: No local invocations]. `forward`: whether
/// the server should forward this packet to all other clients upon receival from a client (Client -> Server -> Other
/// Clients). [Default: Don't Forward Client Invocations]. `unreliable`: whether the packet for this method is sent with
/// UDP instead of TCP. UDP is faster, but is prone to packet loss and duplication. `priority`: priority of this event.
///
/// Port note: also `packet = "AdminRequestCallPacket"`, the name javac gives the generated packet class (the packet IDs
/// follow the Java registration order, `remote/packet_order.txt`).
pub const REMOTE: &str = "remote";
/// `@TypeIOHandler`
pub const TYPE_IO_HANDLER: &str = "type_io_handler";

//endregion

// port of: Mindustry-160.8/annotations/src/main/java/mindustry/annotations/remote/MethodEntry.java

use crate::annotations::annotations::{Loc, PacketPriority, Variant};
use crate::annotations::base_processor::SourceUnit;

/// Class that repesents a remote method to be constructed and put into a class.
pub struct MethodEntry<'a> {
    /// Simple target class name.
    pub class_name: String,
    /// Path of the target function (`crate::net::net_server::NetServer::admin_request`).
    pub target_method: Vec<String>,
    /// Simple name of the generated packet class.
    pub packet_class_name: String,
    /// Whether this method can be called on a client/server.
    pub where_: Loc,
    /// Whether an additional 'one' and 'all' method variant is generated. At least one of these must be true.
    /// Only applicable to client (server-invoked) methods.
    pub target: Variant,
    /// Whether this method is called locally as well as remotely.
    pub local: Loc,
    /// Whether this method is unreliable and uses UDP.
    pub unreliable: bool,
    /// Whether to forward this method call to all other clients when a client invokes it. Server only.
    pub forward: bool,
    /// Unique method ID.
    pub id: i32,
    /// The function name (`adminRequest` in snake case).
    pub name: String,
    /// Name and Rust type of each parameter.
    pub params: Vec<(String, syn::Type)>,
    /// The assigned packet priority. Only used in clients.
    pub priority: PacketPriority,
    pub unit: &'a SourceUnit,
}

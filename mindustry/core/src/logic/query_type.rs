// port of: Mindustry-160.8/core/src/mindustry/logic/QueryType.java

arc_core::java_enum! {
    pub enum QueryType {
        unit,
        building,
        bullet,
    }
}

impl QueryType {
    /// `queryable` (TODO in Java: bullets are bugged due to stale references w/ pooling and thus not query-able.)
    pub const queryable: &'static [QueryType] = &[QueryType::unit, QueryType::building];
}

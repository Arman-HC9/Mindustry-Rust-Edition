// port of: Arc-160.8/extensions/arcnet/src/arc/net/dns/SRVRecord.java

use std::cmp::Ordering;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SRVRecord {
    pub ttl: i64,
    pub priority: i32,
    pub weight: i32,
    pub port: i32,
    pub target: String,
}

impl SRVRecord {
    pub fn new(ttl: i64, priority: i32, weight: i32, port: i32, target: String) -> Self {
        SRVRecord { ttl, priority, weight, port, target }
    }

    /// `compareTo(SRVRecord o)`: by priority, then weight.
    pub fn compare_to(&self, o: &SRVRecord) -> Ordering {
        if self.priority != o.priority { self.priority.cmp(&o.priority) } else { self.weight.cmp(&o.weight) }
    }
}

impl fmt::Display for SRVRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SRVRecord{{ttl={}, priority={}, weight={}, port={}, target='{}'}}", self.ttl, self.priority, self.weight, self.port, self.target)
    }
}

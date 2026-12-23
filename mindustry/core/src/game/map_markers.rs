// port of: Mindustry-160.8/core/src/mindustry/game/MapMarkers.java

use std::io::{self, BufRead, Read};

use arc_core::rt::jio::{DataInput, DataOutput};
use arc_core::rt::reflect::{DynMap, Obj, Value, INT_MAP};
use arc_core::struct_::int_map::IntMap;
use arc_core::struct_::seq::Seq;

use crate::game::map_objectives::{with_marker, MarkerList, OBJECTIVE_MARKER_CLASS};
use crate::io::json_io::JsonIO;

/// `MapMarkers`
pub struct MapMarkers {
    /// Maps marker unique ID to marker.
    map: IntMap<Obj>,
    pub world_markers: Seq<Obj>,
    pub map_markers: Seq<Obj>,
    pub light_markers: Seq<Obj>,
}

impl Default for MapMarkers {
    fn default() -> Self {
        Self::new()
    }
}

/// One-byte-at-a-time `BufRead` over a `DataInput`, so that the UBJSON reader consumes exactly the bytes of its value.
pub(crate) struct OneByte<'a> {
    pub(crate) input: &'a mut dyn DataInput,
    pub(crate) byte: [u8; 1],
    pub(crate) has: bool,
}

impl Read for OneByte<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        // exactly one byte: nothing is ever read ahead of what the parser asks for
        match self.input.read_fully(&mut buf[..1]) {
            Ok(()) => Ok(1),
            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => Ok(0),
            Err(e) => Err(e),
        }
    }
}

impl BufRead for OneByte<'_> {
    /// Java's `available() > 0` does not consume anything, and a `DataInput` cannot un-read: the peek of the UBJSON reader
    /// (`available`) is answered with a dummy byte, `read` is the only method that touches the input.
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        Ok(&self.byte)
    }

    fn consume(&mut self, _amt: usize) {}
}

impl MapMarkers {
    /// `MapMarkers()`
    pub fn new() -> MapMarkers {
        MapMarkers { map: IntMap::new(), world_markers: Seq::with_ordered(false), map_markers: Seq::with_ordered(false), light_markers: Seq::with_ordered(false) }
    }

    fn list(&mut self, which: MarkerList) -> &mut Seq<Obj> {
        match which {
            MarkerList::World => &mut self.world_markers,
            MarkerList::Map => &mut self.map_markers,
            MarkerList::Light => &mut self.light_markers,
        }
    }

    fn index(which: MarkerList, m: &Obj) -> i32 {
        with_marker(m, |m| match which {
            MarkerList::World => m.world(),
            MarkerList::Map => m.minimap(),
            MarkerList::Light => m.light(),
        })
        .unwrap_or(-1)
    }

    fn set_index(which: MarkerList, m: &Obj, i: i32) {
        with_marker(m, |m| match which {
            MarkerList::World => m.set_world(i),
            MarkerList::Map => m.set_minimap(i),
            MarkerList::Light => m.set_light(i),
        });
    }

    /// `clear()`
    pub fn clear(&mut self) {
        self.world_markers.clear();
        self.map_markers.clear();
        self.light_markers.clear();
        self.map.clear();
    }

    /// `add(int id, ObjectiveMarker marker)`
    pub fn add(&mut self, id: i32, marker: Option<Obj>) {
        let Some(marker) = marker else { return };
        let prev = self.map.put(id, marker.clone());
        for which in [MarkerList::World, MarkerList::Map, MarkerList::Light] {
            self.set_marker(which, &marker, prev.as_ref());
        }
    }

    /// `remove(int id)`
    pub fn remove(&mut self, id: i32) {
        if let Some(prev) = self.map.remove(id) {
            for which in [MarkerList::World, MarkerList::Map, MarkerList::Light] {
                let index = Self::index(which, &prev);
                self.remove_from(which, index);
            }
        }
    }

    /// `get(int id)`
    pub fn get(&self, id: i32) -> Option<Obj> {
        self.map.get(id).cloned()
    }

    /// `has(int id)`
    pub fn has(&self, id: i32) -> bool {
        self.get(id).is_some()
    }

    /// `size()`
    pub fn size(&self) -> i32 {
        self.map.size()
    }

    /// every marker with its id (no Java equivalent: for the tests)
    pub fn entries(&self) -> Vec<(i32, Obj)> {
        self.map.entries().map(|(k, v)| (k, v.clone())).collect()
    }

    /// `write(DataOutput stream)`
    pub fn write(&self, stream: &mut dyn DataOutput) -> io::Result<()> {
        let mut m = DynMap::new(&INT_MAP);
        for (k, v) in self.map.entries() {
            m.put(Value::Int(k), Value::Obj(v.clone()));
        }
        JsonIO::write_bytes(&Value::obj(m), &OBJECTIVE_MARKER_CLASS, stream)
    }

    /// `read(DataInput stream)`
    pub fn read(&mut self, stream: &mut dyn DataInput) -> io::Result<()> {
        self.world_markers.clear();
        self.map_markers.clear();
        self.light_markers.clear();
        let value = JsonIO::read_bytes(&INT_MAP, &OBJECTIVE_MARKER_CLASS, stream)?;
        self.map = IntMap::new();
        let Value::Obj(o) = value else { return Ok(()) };
        let entries: Vec<(Value, Value)> = o.borrow().downcast_ref::<DynMap>().map(|m| m.entries.clone()).unwrap_or_default();
        for (k, v) in entries {
            let (Value::Int(k), Value::Obj(marker)) = (k, v) else { continue };
            self.map.put(k, marker.clone());
        }
        let markers: Vec<Obj> = self.map.entries().map(|(_, v)| v.clone()).collect();
        for marker in markers {
            let (w, mm, l) = with_marker(&marker, |m| (m.world(), m.minimap(), m.light())).unwrap_or((-1, -1, -1));
            if w != -1 {
                let i = self.world_markers.add(marker.clone()).size() - 1;
                with_marker(&marker, |m| m.set_world(i));
            }
            if mm != -1 {
                let i = self.map_markers.add(marker.clone()).size() - 1;
                with_marker(&marker, |m| m.set_minimap(i));
            }
            if l != -1 {
                let i = self.light_markers.add(marker.clone()).size() - 1;
                with_marker(&marker, |m| m.set_light(i));
            }
        }
        Ok(())
    }

    /// `updateMarker(Seq<ObjectiveMarker> markers, ObjectiveMarker marker, boolean visible, getter, setter)`
    pub fn update_marker(&mut self, which: MarkerList, marker: &Obj, visible: bool) {
        let cur = Self::index(which, marker);
        if (cur != -1) == visible {
            return; // nothing to change
        }
        if !visible {
            let last = self.list(which).peek().clone();
            Self::set_index(which, &last, cur);
            self.list(which).remove(cur);
            Self::set_index(which, marker, -1);
        } else {
            let size = self.list(which).size();
            Self::set_index(which, marker, size);
            self.list(which).add(marker.clone());
        }
    }

    fn set_marker(&mut self, which: MarkerList, curr: &Obj, prev: Option<&Obj>) {
        let curr_index = Self::index(which, curr);
        let prev_index = prev.map(|p| Self::index(which, p)).unwrap_or(-1);
        if prev.is_some() && prev_index != -1 {
            if curr_index != -1 {
                // both markers visible, replace previous with current
                Self::set_index(which, curr, prev_index);
                self.list(which).set(prev_index, curr.clone());
            } else {
                // previous marker visible but not current
                let last = self.list(which).peek().clone();
                Self::set_index(which, &last, prev_index);
                self.list(which).remove(prev_index);
            }
        } else if curr_index != -1 {
            let size = self.list(which).size();
            Self::set_index(which, curr, size);
            self.list(which).add(curr.clone());
        }
    }

    fn remove_from(&mut self, which: MarkerList, index: i32) {
        if index != -1 {
            let last = self.list(which).peek().clone();
            Self::set_index(which, &last, index);
            self.list(which).remove(index);
        }
    }
}

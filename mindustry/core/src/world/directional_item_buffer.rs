// port of: Mindustry-160.8/core/src/mindustry/world/DirectionalItemBuffer.java

use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::util::time::Time;

use crate::gen_::{BufferItem, BufferItemLegacy};
use crate::type_::item::Item;
use crate::vars::Vars;

/// `BufferItemStruct`: read by the struct generator (`gen_::BufferItem`).
#[cfg(any())]
#[struct_]
struct BufferItemStruct {
    item: i16,
    time: f32,
}

/// `BufferItemLegacyStruct`: read by the struct generator (`gen_::BufferItemLegacy`).
#[cfg(any())]
#[struct_]
struct BufferItemLegacyStruct {
    item: i8,
    time: f32,
}

/// `DirectionalItemBuffer`
pub struct DirectionalItemBuffer {
    pub buffers: Vec<Vec<i64>>,
    pub indexes: [i32; 5],
}

impl DirectionalItemBuffer {
    /// `DirectionalItemBuffer(int capacity)`
    pub fn new(capacity: i32) -> DirectionalItemBuffer {
        DirectionalItemBuffer { buffers: vec![vec![0; capacity as usize]; 4], indexes: [0; 5] }
    }

    /// `accepts(int buffer)`
    pub fn accepts(&self, buffer: i32) -> bool {
        self.indexes[buffer as usize] < self.buffers[buffer as usize].len() as i32
    }

    /// `accept(int buffer, Item item)`
    pub fn accept(&mut self, buffer: i32, item: &Item) {
        if !self.accepts(buffer) {
            return;
        }
        let b = buffer as usize;
        let i = self.indexes[b] as usize;
        self.indexes[b] += 1;
        self.buffers[b][i] = BufferItem::get(item.id.get(), Time::get().time);
    }

    /// `poll(int buffer, float speed)`
    pub fn poll(&self, buffer: i32, speed: f32) -> Option<&'static Item> {
        let b = buffer as usize;
        if self.indexes[b] > 0 {
            let l = self.buffers[b][0];
            let time = BufferItem::time(l);
            let now = Time::get().time;
            if now >= time + speed || now < time {
                return Vars::content().item(BufferItem::item(l) as i32);
            }
        }
        None
    }

    /// `remove(int buffer)`
    pub fn remove(&mut self, buffer: i32) {
        let b = buffer as usize;
        let n = (self.indexes[b] - 1).max(0) as usize;
        self.buffers[b].copy_within(1..1 + n, 0);
        self.indexes[b] -= 1;
    }

    /// `write(Writes write)`
    pub fn write(&self, write: &mut Writes) {
        for i in 0..4 {
            write.b(self.indexes[i]);
            write.b(self.buffers[i].len() as i32);
            for &l in &self.buffers[i] {
                write.l(l);
            }
        }
    }

    /// `read(Reads read)`
    pub fn read(&mut self, read: &mut Reads) {
        self.read_legacy(read, false);
    }

    /// `read(Reads read, boolean legacy)`
    pub fn read_legacy(&mut self, read: &mut Reads, legacy: bool) {
        for i in 0..4 {
            self.indexes[i] = read.b() as i32;
            let length = read.b();

            for j in 0..length as usize {
                let mut value = read.l();
                if legacy {
                    // read value as the old format with 1-byte items, and create a new one with the new 2-byte format
                    value = BufferItem::get(BufferItemLegacy::item(value) as i16, BufferItemLegacy::time(value));
                }

                if j < self.buffers[i].len() {
                    self.buffers[i][j] = value;
                }
            }
        }
    }
}

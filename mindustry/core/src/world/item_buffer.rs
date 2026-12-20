// port of: Mindustry-160.8/core/src/mindustry/world/ItemBuffer.java

use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::util::time::Time;

use crate::gen_::TimeItem;
use crate::type_::item::Item;
use crate::vars::Vars;

/// `TimeItemStruct`: read by the struct generator (`gen_::TimeItem`).
#[cfg(any())]
#[struct_]
struct TimeItemStruct {
    data: i16,
    item: i16,
    time: f32,
}

/// `ItemBuffer`
pub struct ItemBuffer {
    buffer: Vec<i64>,
    index: i32,
}

impl ItemBuffer {
    /// `ItemBuffer(int capacity)`
    pub fn new(capacity: i32) -> ItemBuffer {
        ItemBuffer { buffer: vec![0; capacity as usize], index: 0 }
    }

    /// `accepts()`
    pub fn accepts(&self) -> bool {
        self.index < self.buffer.len() as i32
    }

    /// `accept(Item item, short data)`
    pub fn accept_data(&mut self, item: &Item, data: i16) {
        // if(!accepts()) return;
        let i = self.index as usize;
        self.index += 1;
        self.buffer[i] = TimeItem::get(data, item.id.get(), Time::get().time);
    }

    /// `accept(Item item)`
    pub fn accept(&mut self, item: &Item) {
        self.accept_data(item, -1);
    }

    /// `poll(float speed)`
    pub fn poll(&self, speed: f32) -> Option<&'static Item> {
        if self.index > 0 {
            let l = self.buffer[0];
            let time = TimeItem::time(l);
            let now = Time::get().time;
            if now >= time + speed || now < time {
                return Vars::content().item(TimeItem::item(l) as i32);
            }
        }
        None
    }

    /// `remove()`
    pub fn remove(&mut self) {
        // System.arraycopy(buffer, 1, buffer, 0, index - 1)
        let n = (self.index - 1).max(0) as usize;
        self.buffer.copy_within(1..1 + n, 0);
        self.index -= 1;
    }

    /// `write(Writes write)`
    pub fn write(&self, write: &mut Writes) {
        write.b(self.index);
        write.b(self.buffer.len() as i32);
        for &l in &self.buffer {
            write.l(l);
        }
    }

    /// `read(Reads read)`
    pub fn read(&mut self, read: &mut Reads) {
        self.index = read.b() as i32;
        let length = read.b();
        for i in 0..length as i32 {
            let l = read.l();
            if (i as usize) < self.buffer.len() {
                self.buffer[i as usize] = l;
            }
        }
        self.index = std::cmp::min(self.index, length as i32 - 1);
    }
}

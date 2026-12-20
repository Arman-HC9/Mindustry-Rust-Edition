// port of: Arc-160.8/arc-core/src/arc/graphics/gl/SpriteIndices.java

//! The index buffer shared by all sprite batches: quads of two triangles (0 1 2, 2 3 0).
//! Port notes: the shared buffer is an `Rc<RefCell<dyn IndexData>>` (meshes hold it like the Java reference); its `dispose()`
//! does nothing (the Java anonymous subclass).

use std::cell::RefCell;
use std::rc::Rc;

use super::index_buffer_object::IndexBufferObject;
use super::index_data::IndexData;
use crate::rt::nio_typed::ShortBuffer;
use crate::util::disposable::Disposable;

const MAX_INDICES: i32 = 8192 * 2;

pub type IndexDataRef = Rc<RefCell<dyn IndexData>>;

thread_local! {
    static INDEX_DATA: RefCell<Option<IndexDataRef>> = const { RefCell::new(None) };
}

/// `new IndexBufferObject(true, n){ public void dispose(){} }`
struct NeverDisposed(IndexBufferObject);

impl Disposable for NeverDisposed {
    fn dispose(&mut self) {
        //there is never a need to dispose this index buffer
    }
}

impl IndexData for NeverDisposed {
    fn size(&self) -> i32 {
        self.0.size()
    }

    fn max(&self) -> i32 {
        self.0.max()
    }

    fn set(&mut self, indices: &[i16], offset: i32, count: i32) {
        self.0.set(indices, offset, count)
    }

    fn set_buffer(&mut self, indices: &mut ShortBuffer) {
        self.0.set_buffer(indices)
    }

    fn update(&mut self, target_offset: i32, indices: &[i16], offset: i32, count: i32) {
        self.0.update(target_offset, indices, offset, count)
    }

    fn buffer(&mut self) -> &mut ShortBuffer {
        self.0.buffer()
    }

    fn bind(&mut self) {
        self.0.bind()
    }

    fn unbind(&mut self) {
        self.0.unbind()
    }
}

pub struct SpriteIndices;

impl SpriteIndices {
    pub fn get() -> IndexDataRef {
        INDEX_DATA.with(|d| {
            d.borrow_mut()
                .get_or_insert_with(|| {
                    let mut j: i32 = 0;
                    let len = (MAX_INDICES * 6) as usize;
                    let mut indices = vec![0i16; len];
                    let mut i = 0;
                    while i < len {
                        indices[i] = j as i16;
                        indices[i + 1] = (j + 1) as i16;
                        indices[i + 2] = (j + 2) as i16;
                        indices[i + 3] = (j + 2) as i16;
                        indices[i + 4] = (j + 3) as i16;
                        indices[i + 5] = j as i16;
                        i += 6;
                        j += 4;
                    }
                    let mut data = NeverDisposed(IndexBufferObject::new_static(true, len as i32));
                    data.set(&indices, 0, len as i32);
                    Rc::new(RefCell::new(data))
                })
                .clone()
        })
    }
}

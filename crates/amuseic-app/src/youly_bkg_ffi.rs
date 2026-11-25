use amuseic_lyrics::youly::dynamic_bkg::make_pinch_mesh;

#[repr(C)]
pub struct YouLyPinchMeshFFI {
    pub vertices: *mut f32,
    pub vertex_floats: usize,
    pub indices: *mut u16,
    pub index_count: usize,
}

#[unsafe(no_mangle)]
pub extern "C" fn youly_make_pinch_mesh(
    landscape: bool,
    strength: f64,
    preset_idx: i32,
) -> YouLyPinchMeshFFI {
    let idx = if preset_idx >= 0 {
        (preset_idx as usize) % 5
    } else {
        0
    };
    let geom = make_pinch_mesh(landscape, strength, idx);
    let mut verts = geom.vertices.into_boxed_slice();
    let mut idxs = geom.indices.into_boxed_slice();
    let v_len = verts.len();
    let i_len = idxs.len();
    let v_ptr = verts.as_mut_ptr();
    let i_ptr = idxs.as_mut_ptr();
    std::mem::forget(verts);
    std::mem::forget(idxs);
    YouLyPinchMeshFFI {
        vertices: v_ptr,
        vertex_floats: v_len,
        indices: i_ptr,
        index_count: i_len,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn youly_free_pinch_mesh(mesh: YouLyPinchMeshFFI) {
    unsafe {
        if !mesh.vertices.is_null() && mesh.vertex_floats > 0 {
            let _ = Box::from_raw(std::ptr::slice_from_raw_parts_mut(
                mesh.vertices,
                mesh.vertex_floats,
            ));
        }
        if !mesh.indices.is_null() && mesh.index_count > 0 {
            let _ = Box::from_raw(std::ptr::slice_from_raw_parts_mut(
                mesh.indices,
                mesh.index_count,
            ));
        }
    }
}

macro_rules! new_id {
    ($it:ident) => {
        index_vec::define_index_type! {
            pub struct $it = u32;
            MAX_INDEX = u32::MAX as usize;
            DISPLAY_FORMAT = "{}";
        }
        impl $it {
            pub fn idx(self) -> usize {
                <Self as Into<usize>>::into(self)
            }
            pub fn from_idx(x: usize) -> Self {
                <Self as From<usize>>::from(x)
            }
        }
    };
}
pub(crate) use new_id;

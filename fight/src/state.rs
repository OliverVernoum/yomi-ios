use gdnative::prelude::*;

#[derive(NativeClass)]
#[inherit(Reference)]
pub struct NativeMethods;

#[methods]
impl NativeMethods {
    fn new(_owner: &Reference) -> Self {
        Self
    }

    /// Copies every property named in `from_state.property_list`. Lists stay shared, as in the original.
    #[method]
    fn copy_state(&self, from_state: Ref<Node>, to_state: Ref<Node>) {
        let (from, to) = unsafe { (from_state.assume_safe(), to_state.assume_safe()) };
        let names = from.get("property_list").to::<PoolArray<GodotString>>().unwrap();
        for name in names.read().iter() {
            to.set(name.clone(), from.get(name.clone()));
        }
    }
}

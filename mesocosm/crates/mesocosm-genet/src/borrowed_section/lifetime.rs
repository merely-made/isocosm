use super::SceneHandle;

impl SceneHandle {
    pub(crate) fn lifetime(&self) -> u64 {
        self.lifetime.get()
    }
    pub(crate) fn is_lifetime(&self, lifetime: u64) -> bool {
        self.lifetime() == lifetime
    }
    pub(crate) fn revoke_source(&self) {
        self.lifetime.set(
            self.lifetime()
                .checked_add(1)
                .expect("scene source lifetime exhausted"),
        );
        self.input.borrow_mut().take();
    }
    pub fn clear(&self) -> bool {
        self.error.borrow_mut().take();
        let had_input = self.input.borrow().is_some();
        if had_input {
            self.revoke_source();
        }
        had_input
    }
}

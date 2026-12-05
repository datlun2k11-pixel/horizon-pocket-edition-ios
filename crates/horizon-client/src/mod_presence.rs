//! Horizon PE: mods a player's build may add, said to the edition's own mods that do the same
//! work. Horizon Physics (an older-format mod of the Catalog) crumbles broken blocks, collapses
//! what lost its support and throws dropped items about; this edition's Physics and Block Debris,
//! in every build, do some of the same, so with both a block broke twice, a collapse came down
//! twice and the two mods fought over the same particles and items. Horizon Physics says each
//! frame whether it is at work (`set_horizon_physics`, from its world hook), and the edition's
//! two step aside meanwhile (`horizon_physics`). TreeFall fells a whole tree at once, before
//! Horizon Physics could see the cut: while Horizon Physics collapses things, TreeFall leaves it
//! the trees (`horizon_physics_collapse`).

use std::sync::atomic::{AtomicBool, Ordering};

static HORIZON_PHYSICS: AtomicBool = AtomicBool::new(false);
static HORIZON_PHYSICS_COLLAPSE: AtomicBool = AtomicBool::new(false);

/// Horizon Physics is at work (true) or not, this frame.
pub fn set_horizon_physics(on: bool) {
    HORIZON_PHYSICS.store(on, Ordering::Relaxed);
}

/// Whether Horizon Physics is at work: the edition's Physics and Block Debris leave it the
/// blocks, the collapses and the items.
pub fn horizon_physics() -> bool {
    HORIZON_PHYSICS.load(Ordering::Relaxed)
}

/// Horizon Physics brings down what lost its support (its Collapse setting), this frame.
pub fn set_horizon_physics_collapse(on: bool) {
    HORIZON_PHYSICS_COLLAPSE.store(on, Ordering::Relaxed);
}

/// Whether Horizon Physics brings down what lost its support: TreeFall leaves it the trees, so a
/// cut tree tips over and falls as whole blocks instead of going all at once.
pub fn horizon_physics_collapse() -> bool {
    HORIZON_PHYSICS_COLLAPSE.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    #[test]
    fn horizon_physics_says_whether_it_is_at_work() {
        assert!(!super::horizon_physics());
        super::set_horizon_physics(true);
        assert!(super::horizon_physics());
        super::set_horizon_physics(false);
        assert!(!super::horizon_physics());
        assert!(!super::horizon_physics_collapse());
        super::set_horizon_physics_collapse(true);
        assert!(super::horizon_physics_collapse());
        super::set_horizon_physics_collapse(false);
        assert!(!super::horizon_physics_collapse());
    }
}

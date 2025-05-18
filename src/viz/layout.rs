
use std::collections::HashMap;

pub struct PaneLayout {
    pub modules: HashMap< String, ModulePos >,
}

pub struct ModulePos {
    pub x: f64,
    pub y: f64,
    pub max_morphisms: u32,
    pub next_pos_count: u32,
}

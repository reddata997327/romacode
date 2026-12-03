//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/util/scroll.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { MacOSScrollAccel, type ScrollAcceleration } from "@romatui/core"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScrollConfig {
    pub scroll: Option<String /* { */>,
    pub acceleration: Option<bool>,
    pub speed: Option<f64>,
}
#[derive(Debug, Clone, Default)]
pub struct CustomSpeedScroll {
}

impl CustomSpeedScroll {
    pub fn new(_private_speed__number: String) -> Self {
        Default::default()
    }

    // Original TypeScript signature (returns number).
    pub fn tick(__now: f64) {
        // tick(_now?: number): number {
        //     return this.speed
    }
    pub fn reset() {
        // reset(): void {
    }
}
// Original TypeScript signature (returns ScrollAcceleration).
pub fn getScrollAcceleration(_config: ScrollConfig) {
    // if (config?.scroll?.acceleration) {
    //     return new MacOSScrollAccel()
    //   }
    //   if (config?.scroll?.speed !== undefined) {
    //     return new CustomSpeedScroll(config.scroll.speed)
    //   }
    //
    //   return new CustomSpeedScroll(3)
}

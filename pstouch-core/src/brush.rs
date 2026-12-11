//! Brush engine with Smooth Draw stroke stabilization (DESIGN.md §13).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StrokePoint {
    pub x: f32,
    pub y: f32,
    pub pressure: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BrushConfig {
    pub size: f32,
    pub hardness: f32,
    pub opacity: f32,
    pub flow: f32,
    /// Smooth Draw stabilization factor in [0.0, 1.0] (0 = off, 1 = max smooth)
    pub smoothing: f32,
}

impl Default for BrushConfig {
    fn default() -> Self {
        Self {
            size: 24.0,
            hardness: 0.8,
            opacity: 1.0,
            flow: 1.0,
            smoothing: 0.35,
        }
    }
}

/// Real-time exponential moving average (EMA) stroke stabilizer for Smooth Draw.
#[derive(Debug, Clone)]
pub struct SmoothDrawFilter {
    smoothing: f32,
    last: Option<StrokePoint>,
}

impl SmoothDrawFilter {
    pub fn new(smoothing: f32) -> Self {
        Self {
            smoothing: smoothing.clamp(0.0, 0.98),
            last: None,
        }
    }

    pub fn reset(&mut self) {
        self.last = None;
    }

    pub fn push(&mut self, point: StrokePoint) -> StrokePoint {
        let Some(prev) = self.last else {
            self.last = Some(point);
            return point;
        };
        let alpha = 1.0 - self.smoothing;
        let filtered = StrokePoint {
            x: prev.x + alpha * (point.x - prev.x),
            y: prev.y + alpha * (point.y - prev.y),
            pressure: prev.pressure + alpha * (point.pressure - prev.pressure),
        };
        self.last = Some(filtered);
        filtered
    }
}

use serde::{Deserialize, Serialize};

pub const DEFAULT_WIDTH: usize = 32;
pub const DEFAULT_HEIGHT: usize = 32;

// Custom Color struct to ensure simple serialization
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PixelColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Default for PixelColor {
    fn default() -> Self {
        Self { r: 0, g: 0, b: 0, a: 0 } // Transparent by default
    }
}

impl From<PixelColor> for image::Rgba<u8> {
    fn from(c: PixelColor) -> Self {
        image::Rgba([c.r, c.g, c.b, c.a])
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Layer {
    pub id: String,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub pixels: Vec<PixelColor>,
}

impl Layer {
    pub fn new(id: String, name: String, width: usize, height: usize) -> Self {
        Self {
            id,
            name,
            visible: true,
            locked: false,
            pixels: vec![PixelColor::default(); width * height],
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Canvas {
    pub width: usize,
    pub height: usize,
    pub pixel_scale: usize,
    pub layers: Vec<Layer>,
}

impl Default for Canvas {
    fn default() -> Self {
        Self::new(DEFAULT_WIDTH, DEFAULT_HEIGHT, 10)
    }
}

impl Canvas {
    pub fn new(width: usize, height: usize, pixel_scale: usize) -> Self {
        let first_layer = Layer::new("layer-1".to_string(), "Layer 1".to_string(), width, height);
        Self {
            width,
            height,
            pixel_scale,
            layers: vec![first_layer],
        }
    }

    pub fn get_composited_pixel(&self, x: usize, y: usize) -> Option<PixelColor> {
        if x >= self.width || y >= self.height {
            return None;
        }

        let mut final_color = PixelColor::default(); // Transparent
        
        // Composite from bottom to top (layers[0] is bottom)
        for layer in &self.layers {
            if !layer.visible {
                continue;
            }
            
            let idx = y * self.width + x;
            let layer_pixel = layer.pixels[idx];
            
            if layer_pixel.a == 0 {
                continue;
            }

            if layer_pixel.a == 255 {
                final_color = layer_pixel;
            } else {
                // Simple alpha blending for pixel art
                let alpha = layer_pixel.a as f32 / 255.0;
                let inv_alpha = 1.0 - alpha;
                
                final_color.r = (layer_pixel.r as f32 * alpha + final_color.r as f32 * inv_alpha) as u8;
                final_color.g = (layer_pixel.g as f32 * alpha + final_color.g as f32 * inv_alpha) as u8;
                final_color.b = (layer_pixel.b as f32 * alpha + final_color.b as f32 * inv_alpha) as u8;
                final_color.a = (layer_pixel.a as f32 + final_color.a as f32 * inv_alpha) as u8;
            }
        }
        
        Some(final_color)
    }

    pub fn resize(&mut self, new_width: usize, new_height: usize) {
        for layer in &mut self.layers {
            let mut new_pixels = vec![PixelColor::default(); new_width * new_height];
            
            for y in 0..self.height.min(new_height) {
                for x in 0..self.width.min(new_width) {
                    new_pixels[y * new_width + x] = layer.pixels[y * self.width + x];
                }
            }
            layer.pixels = new_pixels;
        }
        
        self.width = new_width;
        self.height = new_height;
    }
}

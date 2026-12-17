//! Early linear framebuffer drawing, adapted from MyOS `drivers/video/video.c`
//! (BogdanSalov/myos, ae520690551132227a8ffd68f1b05c6e715387af,
//! Apache-2.0). Mapping and device ownership remain the caller's responsibility.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PixelFormat {
    pub red: u32,
    pub green: u32,
    pub blue: u32,
}

impl PixelFormat {
    /// Encode RGB components according to the framebuffer's component masks.
    pub fn encode(self, red: u8, green: u8, blue: u8) -> Option<u32> {
        fn component(mask: u32, v: u8) -> Option<u32> {
            if mask == 0 {
                return None;
            }
            let shift = mask.trailing_zeros();
            let max = mask >> shift;
            if max & max.wrapping_add(1) != 0 {
                return None;
            }
            Some((((u64::from(v) * u64::from(max)) / 255) as u32) << shift)
        }
        if self.red & self.green != 0 || self.red & self.blue != 0 || self.green & self.blue != 0 {
            return None;
        }
        Some(
            component(self.red, red)? | component(self.green, green)? | component(self.blue, blue)?,
        )
    }
}

#[derive(Clone, Copy)]
pub struct Geometry {
    pub width: u32,
    pub height: u32,
    pub stride: u32,
}

impl Geometry {
    /// Minimum mapped byte length required for the visible pixels.
    pub fn required_bytes(self) -> Option<usize> {
        if self.width == 0 || self.height == 0 || !self.stride.is_multiple_of(4) {
            return None;
        }
        let row = self.width.checked_mul(4)?;
        if self.stride < row {
            return None;
        }
        let size = u64::from(self.stride)
            .checked_mul(u64::from(self.height - 1))?
            .checked_add(u64::from(row))?;
        usize::try_from(size)
            .ok()
            .filter(|&n| n <= isize::MAX as usize)
    }
}

/// Draw a clipped rectangle into a mapped 32-bit linear framebuffer.
///
/// # Safety
/// `base` must be 4-byte aligned and point to writable device memory spanning
/// `length` bytes, mapped with appropriate device attributes for this use.
/// The caller must hold exclusive write authority for the operation.
pub unsafe fn fill_rect(
    base: *mut u8,
    length: usize,
    geometry: Geometry,
    width: u32,
    height: u32,
    pixel: u32,
) -> bool {
    let Some(required) = geometry.required_bytes() else {
        return false;
    };
    if base.is_null()
        || !(base as usize).is_multiple_of(4)
        || required > length
        || (base as usize).checked_add(required).is_none()
    {
        return false;
    }
    for y in 0..height.min(geometry.height) {
        for x in 0..width.min(geometry.width) {
            let offset = y as usize * geometry.stride as usize + x as usize * 4;
            unsafe {
                base.add(offset).cast::<u32>().write_volatile(pixel.to_le());
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn color_masks_and_scaling() {
        let f = PixelFormat {
            red: 0xf800,
            green: 0x7e0,
            blue: 0x1f,
        };
        assert_eq!(f.encode(255, 255, 0), Some(0xffe0));
        assert_eq!(
            PixelFormat {
                red: 3,
                green: 2,
                blue: 4
            }
            .encode(1, 2, 3),
            None
        );
    }
    #[test]
    fn clips_and_respects_stride_and_extent() {
        let mut pixels = [0u32; 8];
        let g = Geometry {
            width: 2,
            height: 2,
            stride: 16,
        };
        assert!(!unsafe { fill_rect(pixels.as_mut_ptr().cast(), 16, g, 3, 3, 0x1234) });
        assert!(unsafe { fill_rect(pixels.as_mut_ptr().cast(), 32, g, 3, 3, 0x1234) });
        assert_eq!(pixels, [0x1234, 0x1234, 0, 0, 0x1234, 0x1234, 0, 0]);
    }
}

mod font;

/// Allocation-free early text renderer. Text wraps and stops at the lower edge.
/// Glyph layout follows MyOS's 8x8 early console; this does not implement scroll.
pub struct EarlyConsole {
    base: *mut u8,
    geometry: Geometry,
    x: u32,
    y: u32,
    origin_y: u32,
    foreground: u32,
    background: u32,
}

impl EarlyConsole {
    /// # Safety
    /// The framebuffer must remain mapped and writable for this object's
    /// lifetime. The caller must provide exclusive access to its pixels.
    pub unsafe fn new(
        base: *mut u8,
        length: usize,
        geometry: Geometry,
        origin_y: u32,
        foreground: u32,
        background: u32,
    ) -> Option<Self> {
        let required = geometry.required_bytes()?;
        if base.is_null()
            || !(base as usize).is_multiple_of(4)
            || required > length
            || (base as usize).checked_add(required).is_none()
            || geometry.width < 8
            || origin_y.checked_add(8)? > geometry.height
        {
            return None;
        }
        Some(Self {
            base,
            geometry,
            x: 0,
            y: origin_y,
            origin_y,
            foreground,
            background,
        })
    }

    /// Returns false if the remaining text does not fit on the screen.
    pub fn write(&mut self, text: &str) -> bool {
        for ch in text.chars() {
            if ch == '\n' {
                self.x = 0;
                self.y = self.y.saturating_add(8);
                continue;
            }
            if ch == '\r' {
                self.x = 0;
                continue;
            }
            if self.x > self.geometry.width - 8 {
                self.x = 0;
                self.y = self.y.saturating_add(8);
            }
            if self.y > self.geometry.height - 8 {
                return false;
            }
            let c = if (' '..='~').contains(&ch) {
                ch as usize
            } else {
                b'?' as usize
            };
            for (row, &bits) in font::FONT[c].iter().enumerate() {
                for column in 0..8 {
                    let color = if bits & (0x80 >> column) != 0 {
                        self.foreground
                    } else {
                        self.background
                    };
                    let offset = (self.y as usize + row) * self.geometry.stride as usize
                        + (self.x as usize + column) * 4;
                    unsafe {
                        self.base
                            .add(offset)
                            .cast::<u32>()
                            .write_volatile(color.to_le());
                    }
                }
            }
            self.x += 8;
        }
        true
    }

    pub fn reset_cursor(&mut self) {
        self.x = 0;
        self.y = self.origin_y;
    }
}

#[cfg(test)]
mod console_tests {
    use super::*;
    #[test]
    fn renders_glyph_wraps_and_preserves_padding() {
        let mut pixels = [0u32; 20 * 16];
        let g = Geometry {
            width: 16,
            height: 16,
            stride: 80,
        };
        let mut c = unsafe {
            EarlyConsole::new(
                pixels.as_mut_ptr().cast(),
                pixels.len() * 4,
                g,
                0,
                0xffffff,
                7,
            )
        }
        .unwrap();
        assert!(c.write("AAA"));
        assert!(!c.write("\nX"));
        assert_eq!(pixels[20 + 2], 0xffffff);
        assert_eq!(pixels[20 * 9 + 2], 0xffffff);
        assert_eq!(pixels[16], 0);
    }
    #[test]
    fn rejects_invalid_extent_and_small_screen() {
        let mut pixels = [0u32; 64];
        let g = Geometry {
            width: 8,
            height: 8,
            stride: 32,
        };
        assert!(
            unsafe { EarlyConsole::new(pixels.as_mut_ptr().cast(), 255, g, 0, 1, 0) }.is_none()
        );
        assert!(
            unsafe { EarlyConsole::new(pixels.as_mut_ptr().cast(), 256, g, 1, 1, 0) }.is_none()
        );
    }
}

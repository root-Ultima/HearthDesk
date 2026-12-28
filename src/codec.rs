use super::*;
use rayon::prelude::*;
use std::collections::BTreeMap;
pub const TILE: usize = 160;
pub const MAX: usize = 4096;
pub const LIMIT: usize = 4096 * 2160;
pub struct Screen {
    pub size: [usize; 2],
    pub bgra: Vec<u8>,
}
pub fn valid([w, h]: [usize; 2]) -> bool {
    w > 0 && h > 0 && w <= MAX && h <= MAX && w * h <= LIMIT
}
fn grid([w, h]: [usize; 2]) -> usize {
    w.div_ceil(TILE) * h.div_ceil(TILE)
}
pub fn rect([w, h]: [usize; 2], i: usize) -> [usize; 4] {
    let cols = w.div_ceil(TILE);
    let x = i % cols * TILE;
    let y = i / cols * TILE;
    [x, y, TILE.min(w - x), TILE.min(h - y)]
}
#[derive(Default)]
struct Tile {
    pixels: Vec<u8>,
    dirty: Option<Instant>,
}
#[derive(Default)]
pub struct Encoder {
    size: [usize; 2],
    tiles: Vec<Tile>,
    next: usize,
}
impl Encoder {
    pub fn encode(&mut self, frame: Option<&Screen>, quality: u8) -> Res<Vec<u8>> {
        if let Some(f) = frame {
            if !valid(f.size) || f.bgra.len() != f.size[0] * f.size[1] * 4 {
                return Err("Unsupported desktop size".into());
            }
            if f.size != self.size {
                self.size = f.size;
                self.tiles = (0..grid(f.size)).map(|_| Tile::default()).collect();
                self.next = 0
            }
        }
        if !valid(self.size) {
            return Err("No desktop frame".into());
        }
        let now = Instant::now();
        let size = self.size;
        // Send only changed tiles. A bounded background pass restores full color after motion.
        let mut jobs = Vec::new();
        let mut budget = 8;
        for offset in 0..self.tiles.len() {
            let i = (offset + self.next) % self.tiles.len();
            let t = &self.tiles[i];
            let [x, y, w, h] = rect(size, i);
            let changed = frame.is_some_and(|f| {
                t.pixels.is_empty()
                    || (0..h).any(|row| {
                        let from = ((y + row) * size[0] + x) * 4;
                        f.bgra[from..from + w * 4] != t.pixels[row * w * 4..(row + 1) * w * 4]
                    })
            });
            if changed {
                jobs.push((i, true))
            } else if budget > 0
                && t.dirty
                    .is_some_and(|when| now.duration_since(when) >= ms(220))
            {
                jobs.push((i, false));
                budget -= 1
            }
        }
        self.next = (self.next + 8) % self.tiles.len();
        let small = jobs.len() <= 6;
        let mut flags = vec![None; self.tiles.len()];
        for (i, b) in jobs {
            flags[i] = Some(b)
        }
        let parts: Vec<_> = self
            .tiles
            .par_iter_mut()
            .enumerate()
            .filter_map(|(i, t)| {
                let change = flags[i]?;
                let [x, y, w, h] = rect(size, i);
                if change {
                    let f = frame.unwrap();
                    t.pixels.clear();
                    for row in y..y + h {
                        let left = (row * size[0] + x) * 4;
                        t.pixels.extend_from_slice(&f.bgra[left..left + w * 4])
                    }
                }
                let mut bytes = Vec::new();
                let mut kind = 0u8;
                if !change || small || quality >= 90 {
                    bytes = lz4_flex::block::compress(&t.pixels);
                }
                if change && !small && (bytes.is_empty() || bytes.len() > w * h / 3) {
                    kind = 1;
                    bytes.clear();
                    let mut encoder = jpeg_encoder::Encoder::new(&mut bytes, quality);
                    if quality >= 85 {
                        encoder.set_sampling_factor(jpeg_encoder::SamplingFactor::F_1_1)
                    }
                    if encoder
                        .encode(&t.pixels, w as u16, h as u16, jpeg_encoder::ColorType::Bgra)
                        .is_err()
                    {
                        kind = 0;
                        bytes = lz4_flex::block::compress(&t.pixels)
                    }
                }
                t.dirty = (kind == 1).then_some(now);
                Some((i, kind, bytes))
            })
            .collect();
        let mut data = Vec::with_capacity(4 + parts.iter().map(|p| p.2.len() + 7).sum::<usize>());
        for n in size {
            data.extend((n as u16).to_be_bytes())
        }
        for (i, k, b) in parts {
            data.extend((i as u16).to_be_bytes());
            data.push(k);
            data.extend((b.len() as u32).to_be_bytes());
            data.extend(b)
        }
        Ok(data)
    }
}
#[derive(Default)]
pub struct Updates {
    pub size: [usize; 2],
    pub patches: BTreeMap<usize, ColorImage>,
}
impl Updates {
    pub fn merge(&mut self, more: Self) {
        if self.size != more.size {
            self.patches.clear();
            self.size = more.size
        }
        self.patches.extend(more.patches);
    }
}
pub fn unpack(data: &[u8], prior: [usize; 2]) -> Res<Updates> {
    if data.len() < 4 {
        return Err("Truncated desktop".into());
    }
    let size = [
        u16::from_be_bytes([data[0], data[1]]) as usize,
        u16::from_be_bytes([data[2], data[3]]) as usize,
    ];
    if !valid(size) {
        return Err("Invalid desktop size".into());
    }
    let mut bytes = &data[4..];
    let mut jobs = vec![];
    let mut seen = vec![false; grid(size)];
    while !bytes.is_empty() {
        if bytes.len() < 7 {
            return Err("Truncated tile".into());
        }
        let i = u16::from_be_bytes([bytes[0], bytes[1]]) as usize;
        let kind = bytes[2];
        let n = u32::from_be_bytes(bytes[3..7].try_into()?) as usize;
        if i >= seen.len() || seen[i] || n == 0 || n > 150000 || n > bytes.len() - 7 || kind > 1 {
            return Err("Invalid tile".into());
        }
        seen[i] = true;
        jobs.push((i, kind, &bytes[7..7 + n]));
        bytes = &bytes[7 + n..];
    }
    if size != prior && seen.contains(&false) {
        return Err("Incomplete first frame".into());
    }
    let patches = jobs
        .into_par_iter()
        .map(|(i, k, b)| {
            let [_, _, w, h] = rect(size, i);
            let image = if k == 0 {
                let pixels = lz4_flex::block::decompress(b, w * h * 4)
                    .map_err(|_| "Invalid lossless tile")?;
                if pixels.len() != w * h * 4 {
                    return Err("Wrong tile length");
                }
                let colors = pixels
                    .chunks_exact(4)
                    .map(|p| Color32::from_rgb(p[2], p[1], p[0]))
                    .collect();
                ColorImage {
                    size: [w, h],
                    pixels: colors,
                }
            } else {
                let image = decode(b).map_err(|_| "Invalid JPEG tile")?;
                if image.size != [w, h] {
                    return Err("Wrong JPEG dimensions");
                }
                image
            };
            Ok((i, image))
        })
        .collect::<Result<BTreeMap<_, _>, &str>>()?;
    Ok(Updates { size, patches })
}
#[derive(Default)]
pub struct Rate {
    slow: u8,
    fast: u8,
    pub tier: u8,
}
impl Rate {
    pub fn sample(&mut self, d: Duration) {
        if d > ms(28) {
            self.slow += 1;
            self.fast = 0;
            if self.slow >= 4 {
                self.tier = (self.tier + 1).min(2);
                self.slow = 0
            }
        } else {
            self.slow = 0;
            if d < ms(18) {
                self.fast += 1;
                if self.fast >= 60 {
                    self.tier = self.tier.saturating_sub(1);
                    self.fast = 0
                }
            } else {
                self.fast = 0
            }
        }
    }
    pub fn quality(&self) -> u8 {
        [91, 84, 74][self.tier as usize]
    }
}

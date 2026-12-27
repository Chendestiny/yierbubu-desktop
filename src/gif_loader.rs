use gif::{ColorOutput, DecodeOptions, DisposalMethod};
use std::fs;
use std::io::Cursor;
use std::path::Path;

pub struct GifFrame {
    pub delay_ms: u32,
    pub rgba: Vec<u8>,
}

pub struct Gif {
    pub width: u32,
    pub height: u32,
    pub frames: Vec<GifFrame>,
    pub total_ms: u64,
}

impl Gif {
    pub fn frame_at(&self, elapsed_ms: u64) -> usize {
        let t = elapsed_ms % self.total_ms.max(1);
        let mut acc = 0u64;
        for (i, f) in self.frames.iter().enumerate() {
            acc += f.delay_ms as u64;
            if t < acc {
                return i;
            }
        }
        self.frames.len().saturating_sub(1)
    }

    pub fn duration_ms(&self) -> u64 {
        self.total_ms
    }
}

pub fn load_gif(path: &Path) -> Option<Gif> {
    let bytes = fs::read(path).ok()?;
    let mut opts = DecodeOptions::new();
    opts.set_color_output(ColorOutput::RGBA);
    let mut dec = opts.read_info(Cursor::new(bytes)).ok()?;
    let w = dec.width() as usize;
    let h = dec.height() as usize;
    if w == 0 || h == 0 {
        return None;
    }
    let mut canvas = vec![0u8; w * h * 4];
    let mut frames: Vec<GifFrame> = Vec::new();
    let mut total_ms: u64 = 0;

    let mut prev_saved: Option<Vec<u8>> = None;
    let mut prev_rect: Option<(usize, usize, usize, usize)> = None;
    let mut prev_dispose = DisposalMethod::Any;

    loop {
        let frame = match dec.read_next_frame() {
            Ok(Some(f)) => f,
            _ => break,
        };
        let frame = frame.clone();

        // 处理上一帧的 disposal
        if let Some((rx, ry, rw, rh)) = prev_rect {
            match prev_dispose {
                DisposalMethod::Background => {
                    for y in ry..(ry + rh).min(h) {
                        for x in rx..(rx + rw).min(w) {
                            let i = (y * w + x) * 4;
                            canvas[i..i + 4].fill(0);
                        }
                    }
                }
                DisposalMethod::Previous => {
                    if let Some(saved) = prev_saved.take() {
                        canvas = saved;
                    }
                }
                _ => {}
            }
        }

        let dispose = frame.dispose;
        if dispose == DisposalMethod::Previous {
            prev_saved = Some(canvas.clone());
        }

        let fw = frame.width as usize;
        let fh = frame.height as usize;
        let fx = frame.left as usize;
        let fy = frame.top as usize;
        let buf = &frame.buffer;
        for y in 0..fh {
            let cy = fy + y;
            if cy >= h {
                continue;
            }
            for x in 0..fw {
                let cx = fx + x;
                if cx >= w {
                    continue;
                }
                let si = (y * fw + x) * 4;
                let a = buf[si + 3];
                if a == 0 {
                    continue; // 透明像素保留画布已有内容
                }
                let di = (cy * w + cx) * 4;
                canvas[di] = buf[si];
                canvas[di + 1] = buf[si + 1];
                canvas[di + 2] = buf[si + 2];
                canvas[di + 3] = a;
            }
        }

        let delay_ms = if frame.delay == 0 { 80 } else { frame.delay as u32 * 10 };
        frames.push(GifFrame { delay_ms, rgba: canvas.clone() });
        total_ms += delay_ms as u64;
        prev_rect = Some((fx, fy, fw, fh));
        prev_dispose = dispose;
    }

    if frames.is_empty() {
        return None;
    }
    Some(Gif {
        width: w as u32,
        height: h as u32,
        frames,
        total_ms: total_ms.max(1),
    })
}
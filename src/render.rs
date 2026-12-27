use crate::gif_loader::Gif;

pub struct Renderer;

impl Renderer {
    pub fn new() -> Self {
        Renderer
    }

    /// 生成窗口大小的 BGRA 预乘像素缓冲供 UpdateLayeredWindow 使用。
    #[allow(clippy::too_many_arguments)]
    pub fn compose(
        &self,
        size: i32,
        gif: Option<&Gif>,
        frame_idx: usize,
        flip: bool,
        scale_x: f32,
        scale_y: f32,
    ) -> Vec<u32> {
        let n = (size * size) as usize;
        let mut rgba = vec![0u8; n * 4];

        if let Some(gif) = gif {
            if let Some(frame) = gif.frames.get(frame_idx.min(gif.frames.len().saturating_sub(1))) {
                let gw = gif.width as f32;
                let gh = gif.height as f32;
                let contain = (size as f32 / gw).min(size as f32 / gh);
                let dw = gw * contain;
                let dh = gh * contain;
                let ox = (size as f32 - dw) * 0.5;
                let oy = (size as f32 - dh) * 0.5;
                let anchor_x = size as f32 * 0.5;
                let anchor_y = size as f32 * 0.82;
                let sx = scale_x.max(0.2);
                let sy = scale_y.max(0.2);
                // 目标包围盒（考虑 Q 弹缩放）
                let min_x = ((anchor_x + (ox - anchor_x) * sx).floor().max(0.0)) as i32;
                let max_x = ((anchor_x + (ox + dw - anchor_x) * sx).ceil().min(size as f32)) as i32;
                let min_y = ((anchor_y + (oy - anchor_y) * sy).floor().max(0.0)) as i32;
                let max_y = ((anchor_y + (oy + dh - anchor_y) * sy).ceil().min(size as f32)) as i32;

                let src = &frame.rgba;
                let sw = gif.width as i32;
                let sh = gif.height as i32;
                for py in min_y..max_y {
                    for px in min_x..max_x {
                        let lx = anchor_x + (px as f32 + 0.5 - anchor_x) / sx;
                        let ly = anchor_y + (py as f32 + 0.5 - anchor_y) / sy;
                        let mut u = (lx - ox) / dw * gw - 0.5;
                        let v = (ly - oy) / dh * gh - 0.5;
                        if flip {
                            u = (gw - 1.0) - u;
                        }
                        if u < -1.0 || v < -1.0 || u > gw || v > gh {
                            continue;
                        }
                        // 预乘 alpha 的双线性采样（缩小/放大都平滑，避免边缘锯齿）
                        let x0 = u.floor() as i32;
                        let y0 = v.floor() as i32;
                        let fx = u - x0 as f32;
                        let fy = v - y0 as f32;
                        let mut acc_r = 0.0f32;
                        let mut acc_g = 0.0f32;
                        let mut acc_b = 0.0f32;
                        let mut acc_a = 0.0f32;
                        for &(ox, oy, w) in &[
                            (0i32, 0i32, (1.0 - fx) * (1.0 - fy)),
                            (1, 0, fx * (1.0 - fy)),
                            (0, 1, (1.0 - fx) * fy),
                            (1, 1, fx * fy),
                        ] {
                            if w <= 0.0 { continue; }
                            let sx_i = x0 + ox;
                            let sy_i = y0 + oy;
                            if sx_i < 0 || sy_i < 0 || sx_i >= sw || sy_i >= sh { continue; }
                            let si = (sy_i as usize * sw as usize + sx_i as usize) * 4;
                            let a = src[si + 3] as f32;
                            if a <= 0.0 { continue; }
                            let ww = w * a / 255.0;
                            acc_r += src[si] as f32 * ww;
                            acc_g += src[si + 1] as f32 * ww;
                            acc_b += src[si + 2] as f32 * ww;
                            acc_a += ww;
                        }
                        if acc_a <= 0.001 {
                            continue;
                        }
                        let sa = acc_a.clamp(0.0, 1.0);
                        let di = ((py as usize) * size as usize + px as usize) * 4;
                        let da = rgba[di + 3] as f32 / 255.0;
                        let oa = sa + da * (1.0 - sa);
                        if oa <= 0.0 { continue; }
                        // acc_* 是预乘颜色（r*a 加权和），目标是不透明/直通色
                        let dr = rgba[di] as f32;
                        let dg = rgba[di + 1] as f32;
                        let db = rgba[di + 2] as f32;
                        rgba[di] = ((acc_r + dr * da * (1.0 - sa)) / oa).min(255.0) as u8;
                        rgba[di + 1] = ((acc_g + dg * da * (1.0 - sa)) / oa).min(255.0) as u8;
                        rgba[di + 2] = ((acc_b + db * da * (1.0 - sa)) / oa).min(255.0) as u8;
                        rgba[di + 3] = (oa * 255.0).min(255.0) as u8;
                    }
                }
            }
        }

        // RGBA 直通 → BGRA 预乘
        let mut out = vec![0u32; n];
        for i in 0..n {
            let r = rgba[i * 4] as u32;
            let g = rgba[i * 4 + 1] as u32;
            let b = rgba[i * 4 + 2] as u32;
            let a = rgba[i * 4 + 3] as u32;
            let pb = (b * a / 255) & 0xff;
            let pg = (g * a / 255) & 0xff;
            let pr = (r * a / 255) & 0xff;
            out[i] = pb | (pg << 8) | (pr << 16) | (a << 24);
        }
        out
    }
}


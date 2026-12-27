//! Filters, the hall, loudness and the final limiter.

use std::f32::consts::PI;

pub const SR: f32 = 48_000.0;

/// A small, seeded generator, so that a track is the same every time it is rendered.
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03)
    }
    /// Uniform in 0..1.
    pub fn uni(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }
    /// Uniform in -1..1.
    pub fn bi(&mut self) -> f32 {
        self.uni() * 2.0 - 1.0
    }
}

#[derive(Clone, Copy)]
pub struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
}

impl Biquad {
    fn norm(b0: f32, b1: f32, b2: f32, a0: f32, a1: f32, a2: f32) -> Self {
        Biquad { b: [b0 / a0, b1 / a0, b2 / a0], a: [a1 / a0, a2 / a0], z: [0.0; 2] }
    }
    pub fn lowpass(f: f32, q: f32) -> Self {
        let w = 2.0 * PI * (f / SR).min(0.49);
        let (s, c) = w.sin_cos();
        let al = s / (2.0 * q);
        Self::norm((1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0, 1.0 + al, -2.0 * c, 1.0 - al)
    }
    pub fn highpass(f: f32, q: f32) -> Self {
        let w = 2.0 * PI * (f / SR).min(0.49);
        let (s, c) = w.sin_cos();
        let al = s / (2.0 * q);
        Self::norm((1.0 + c) / 2.0, -1.0 - c, (1.0 + c) / 2.0, 1.0 + al, -2.0 * c, 1.0 - al)
    }
    pub fn bandpass(f: f32, q: f32) -> Self {
        let w = 2.0 * PI * (f / SR).min(0.49);
        let (s, c) = w.sin_cos();
        let al = s / (2.0 * q);
        Self::norm(al, 0.0, -al, 1.0 + al, -2.0 * c, 1.0 - al)
    }
    pub fn peak(f: f32, q: f32, db: f32) -> Self {
        let a = 10f32.powf(db / 40.0);
        let w = 2.0 * PI * f / SR;
        let (s, c) = w.sin_cos();
        let al = s / (2.0 * q);
        Self::norm(1.0 + al * a, -2.0 * c, 1.0 - al * a, 1.0 + al / a, -2.0 * c, 1.0 - al / a)
    }
    pub fn shelf(f: f32, db: f32, high: bool) -> Self {
        let a = 10f32.powf(db / 40.0);
        let w = 2.0 * PI * f / SR;
        let (s, c) = w.sin_cos();
        let c = if high { -c } else { c };
        let r = 2.0 * a.sqrt() * s / 2.0 * std::f32::consts::SQRT_2;
        let sg = if high { -1.0 } else { 1.0 };
        Self::norm(
            a * ((a + 1.0) - (a - 1.0) * c + r),
            sg * 2.0 * a * ((a - 1.0) - (a + 1.0) * c),
            a * ((a + 1.0) - (a - 1.0) * c - r),
            (a + 1.0) + (a - 1.0) * c + r,
            sg * -2.0 * ((a - 1.0) + (a + 1.0) * c),
            (a + 1.0) + (a - 1.0) * c - r,
        )
    }
    #[inline]
    pub fn run(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
    pub fn all(mut self, x: &mut [f32]) {
        for v in x {
            *v = self.run(*v);
        }
    }
}

/// Two channels of the same length.
#[derive(Clone, Default)]
pub struct Stereo {
    pub l: Vec<f32>,
    pub r: Vec<f32>,
}

impl Stereo {
    pub fn new(n: usize) -> Self {
        Stereo { l: vec![0.0; n], r: vec![0.0; n] }
    }
    pub fn len(&self) -> usize {
        self.l.len()
    }
    pub fn add(&mut self, o: &Stereo, g: f32) {
        for (a, b) in self.l.iter_mut().zip(&o.l) {
            *a += b * g;
        }
        for (a, b) in self.r.iter_mut().zip(&o.r) {
            *a += b * g;
        }
    }
    pub fn gain(&mut self, g: f32) {
        self.l.iter_mut().chain(self.r.iter_mut()).for_each(|v| *v *= g);
    }
    pub fn filter(&mut self, f: Biquad) {
        f.all(&mut self.l);
        f.all(&mut self.r);
    }
    /// Equal-power pan of a mono sound into the mix. `pan` goes from -1 to 1.
    pub fn put(&mut self, x: &[f32], at: usize, pan: f32, g: f32) {
        let a = (pan.clamp(-1.0, 1.0) + 1.0) * PI / 4.0;
        let (gr, gl) = a.sin_cos();
        for (i, v) in x.iter().enumerate() {
            if at + i >= self.l.len() {
                break;
            }
            self.l[at + i] += v * gl * g;
            self.r[at + i] += v * gr * g;
        }
    }
    pub fn peak(&self) -> f32 {
        self.l.iter().chain(&self.r).fold(0.0, |m, v| m.max(v.abs()))
    }
}

/// Integrated loudness (ITU-R BS.1770), in LUFS, with both gates.
pub fn loudness(s: &Stereo) -> f32 {
    let mut sq = vec![0f64; s.len() / 4800 + 1];
    for ch in [&s.l, &s.r] {
        let mut a = Biquad { b: [1.535_124_9, -2.691_696_2, 1.198_392_8], a: [-1.690_659_3, 0.732_480_8], z: [0.0; 2] };
        let mut b = Biquad { b: [1.0, -2.0, 1.0], a: [-1.990_047_5, 0.990_072_25], z: [0.0; 2] };
        for (i, v) in ch.iter().enumerate() {
            let y = b.run(a.run(*v)) as f64;
            sq[i / 4800] += y * y;
        }
    }
    let blocks: Vec<f64> = sq.windows(4).map(|w| w.iter().sum::<f64>() / 19200.0).collect();
    let db = |p: f64| -0.691 + 10.0 * p.max(1e-20).log10();
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
    let open: Vec<f64> = blocks.into_iter().filter(|p| db(*p) > -70.0).collect();
    if open.is_empty() {
        return -100.0;
    }
    let gate = db(mean(&open)) - 10.0;
    let open: Vec<f64> = open.into_iter().filter(|p| db(*p) > gate).collect();
    db(mean(&open)) as f32
}

/// A concert hall: early reflections, diffusion and a sixteen-line feedback network with moving taps.
pub fn hall(input: &Stereo, t60: f32, bright: f32, size: f32) -> Stereo {
    // The damping of the walls takes its share too.
    let t60 = t60 * 1.3;
    let n = input.len();
    let mut out = Stereo::new(n);
    let pre = (0.018 * size * SR) as usize;
    let ms: [f32; 16] = [
        29.7, 33.1, 37.9, 41.3, 43.7, 47.9, 53.3, 59.1, 61.7, 67.3, 71.9, 76.3, 79.9, 83.7, 89.3, 97.1,
    ];
    let len: Vec<f32> = ms.iter().map(|m| m * size * SR / 1000.0).collect();
    let mut buf: Vec<Vec<f32>> = len.iter().map(|l| vec![0.0; *l as usize + 64]).collect();
    let g: Vec<f32> = len.iter().map(|l| 10f32.powf(-3.0 * l / SR / t60)).collect();
    let mut lp = [0f32; 16];
    let mut dc = [0f32; 16];
    let damp = (-2.0 * PI * bright / SR).exp();
    let mut pos = [0usize; 16];
    // Diffusers, one chain for each side.
    let dl: [[usize; 4]; 2] = [[229, 613, 743, 1039], [251, 571, 797, 1013]];
    let mut db: Vec<Vec<Vec<f32>>> = dl.iter().map(|c| c.iter().map(|l| vec![0.0; *l]).collect()).collect();
    let mut dp = [[0usize; 4]; 2];
    let early: [(f32, f32, usize); 12] = [
        (11.3, 0.50, 0), (14.9, 0.46, 1), (19.7, 0.40, 1), (23.1, 0.38, 0), (28.9, 0.33, 0), (31.7, 0.31, 1),
        (38.3, 0.26, 1), (43.9, 0.24, 0), (51.1, 0.20, 0), (57.7, 0.18, 1), (66.1, 0.14, 1), (73.3, 0.12, 0),
    ];
    let early: Vec<(usize, f32, usize)> =
        early.iter().map(|(m, g, c)| ((m * size * SR / 1000.0) as usize, *g, *c)).collect();
    for i in 0..n {
        let src = |c: usize, d: usize| if i >= d { if c == 0 { input.l[i - d] } else { input.r[i - d] } } else { 0.0 };
        let mut x = [src(0, pre), src(1, pre)];
        for c in 0..2 {
            for k in 0..4 {
                let p = dp[c][k];
                let d = db[c][k][p];
                let v = x[c] - 0.62 * d;
                db[c][k][p] = v;
                x[c] = d + 0.62 * v;
                dp[c][k] = (p + 1) % dl[c][k];
            }
        }
        let mut tap = [0f32; 16];
        let mut sum = 0.0;
        for k in 0..16 {
            let l = buf[k].len();
            let wob = 7.0 * (2.0 * PI * (0.11 + 0.037 * k as f32) * i as f32 / SR + k as f32).sin();
            let d = len[k] + wob;
            let di = d as usize;
            let fr = d - di as f32;
            let a = buf[k][(pos[k] + l - di) % l];
            let b = buf[k][(pos[k] + l - di - 1) % l];
            let v = a + (b - a) * fr;
            lp[k] = v + (lp[k] - v) * damp;
            dc[k] += (lp[k] - dc[k]) * 0.004;
            tap[k] = (lp[k] - dc[k]) * g[k];
            sum += tap[k];
        }
        let (mut l, mut r) = (0.0, 0.0);
        for k in 0..16 {
            let fb = tap[k] - sum * 0.125;
            let len = buf[k].len();
            buf[k][pos[k]] = fb + x[k & 1] * 0.35;
            pos[k] = (pos[k] + 1) % len;
            let s = if (k >> 1) & 1 == 0 { 1.0 } else { -1.0 };
            if k & 1 == 0 { l += tap[k] * s } else { r += tap[k] * s }
        }
        for (d, g, c) in &early {
            let v = src(*c, *d) * g * 0.5;
            if c ^ (d & 1) == 0 { l += v } else { r += v }
        }
        out.l[i] = l;
        out.r[i] = r;
    }
    out
}

/// The last step: gentle glue, loudness and a limiter that looks ahead.
pub fn master(mix: &mut Stereo, lufs: f32) {
    mix.filter(Biquad::highpass(28.0, 0.7));
    mix.filter(Biquad::peak(280.0, 0.8, -1.5));
    mix.filter(Biquad::shelf(9000.0, 1.5, true));
    let g = 10f32.powf((lufs - loudness(mix)) / 20.0);
    mix.gain(g);
    // Glue: 1.7 to 1 over the threshold, slow.
    let mut env = 0f32;
    let thr = 10f32.powf((lufs + 4.0) / 20.0);
    let (at, re) = ((-1.0 / (0.03 * SR)).exp(), (-1.0 / (0.35 * SR)).exp());
    for i in 0..mix.len() {
        let p = (mix.l[i] * mix.l[i] + mix.r[i] * mix.r[i]) * 0.5;
        let c = if p > env { at } else { re };
        env = p + (env - p) * c;
        let r = env.sqrt();
        if r > thr {
            let k = (thr / r).powf(0.41);
            mix.l[i] *= k;
            mix.r[i] *= k;
        }
    }
    for _ in 0..2 {
        let g = 10f32.powf((lufs - loudness(mix)) / 20.0);
        mix.gain(g);
        limit(mix, 0.80);
    }
}

fn limit(mix: &mut Stereo, ceil: f32) {
    let n = mix.len();
    let look = 240usize;
    let need: Vec<f32> = (0..n)
        .map(|i| {
            // The midpoint stands in for the peak between two samples.
            let j = (i + 1).min(n - 1);
            let p = mix.l[i].abs().max(mix.r[i].abs());
            let m = ((mix.l[i] + mix.l[j]) * 0.6).abs().max(((mix.r[i] + mix.r[j]) * 0.6).abs());
            let p = p.max(m);
            if p > ceil { ceil / p } else { 1.0 }
        })
        .collect();
    // Minimum of the window ahead, then a smooth way there and a slow way back.
    let mut dq = std::collections::VecDeque::new();
    let mut min = vec![1f32; n];
    for i in 0..n + look {
        if i < n {
            while dq.back().map_or(false, |b| need[*b] >= need[i]) {
                dq.pop_back();
            }
            dq.push_back(i);
        }
        if i >= look {
            let k = i - look;
            while dq.front().map_or(false, |f| *f < k) {
                dq.pop_front();
            }
            min[k] = dq.front().map_or(1.0, |f| need[*f]);
        }
    }
    let rel = (-1.0 / (0.12 * SR)).exp();
    let mut held = 1f32;
    let mut ring = vec![1f32; look];
    let mut sum = look as f32;
    for i in 0..n {
        held = if min[i] < held { min[i] } else { min[i] + (held - min[i]) * rel };
        sum += held - ring[i % look];
        ring[i % look] = held;
        let g = (sum / look as f32).min(1.0);
        mix.l[i] = (mix.l[i] * g).clamp(-ceil, ceil);
        mix.r[i] = (mix.r[i] * g).clamp(-ceil, ceil);
    }
}

/// Writes a 24-bit WAV file. It only gets its name when it is whole, so a fall never leaves half of one.
pub fn write_wav(path: &std::path::Path, s: &Stereo) -> std::io::Result<()> {
    let n = s.len();
    let bytes = (n * 6) as u32;
    let mut out = Vec::with_capacity(n * 6 + 44);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + bytes).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&(SR as u32).to_le_bytes());
    out.extend_from_slice(&(SR as u32 * 6).to_le_bytes());
    out.extend_from_slice(&6u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&bytes.to_le_bytes());
    for i in 0..n {
        for v in [s.l[i], s.r[i]] {
            let q = (v.clamp(-1.0, 1.0) * 8_388_607.0) as i32;
            out.extend_from_slice(&q.to_le_bytes()[..3]);
        }
    }
    let part = path.with_extension("part");
    let mut f = std::fs::File::create(&part)?;
    std::io::Write::write_all(&mut f, &out)?;
    f.sync_all()?;
    std::fs::rename(part, path)
}

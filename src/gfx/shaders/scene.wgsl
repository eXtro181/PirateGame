// Szene: G-Puffer (Farbe, Normale+Höhe+Glanz, Leuchten), Überlagerung (Nebel, Partikel) und UI.

@group(1) @binding(0) var t_acol: texture_2d_array<f32>;
@group(1) @binding(1) var t_anrm: texture_2d_array<f32>;
@group(1) @binding(2) var t_ccol: texture_2d_array<f32>;
@group(1) @binding(3) var t_cnrm: texture_2d_array<f32>;
@group(1) @binding(4) var t_mask: texture_2d<f32>;
@group(1) @binding(5) var t_noise: texture_2d<f32>;
@group(1) @binding(6) var t_map: texture_2d<f32>;
// nur in der Überlagerung: G-Puffer (Normale + Höhe, Leuchten) für die Verdeckung der Effekte
@group(2) @binding(0) var t_gn: texture_2d<f32>;
@group(2) @binding(1) var t_ge: texture_2d<f32>;

struct VIn {
    @location(0) pos: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) col: vec4<f32>,
    @location(3) ext: vec4<u32>,   // Ebene, Modus, Wind, Flags
    @location(4) prm: vec2<f32>,   // Grundhöhe, Parameter
};
struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) col: vec4<f32>,
    @location(2) @interpolate(flat) ext: vec4<u32>,
    @location(3) prm: vec2<f32>,
    @location(4) world: vec2<f32>,
};

@vertex
fn vs_world(v: VIn, @builtin(vertex_index) vid: u32) -> VOut {
    var o: VOut;
    var p = v.pos;
    // Wind: die oberen Eckpunkte schwingen (Eckennummer aus dem Vertex-Index; die Windstärke steht
    // auf allen vier Ecken, damit der Fragment-Shader Laub erkennt). Böen und Windrichtung kommen
    // aus dem Wetter.
    if (v.ext.z > 0u && (vid & 3u) < 2u) {
        let t = G.screen.z;
        let a = f32(v.ext.z) / 64.0;
        let wind = G.fx2.w;
        let gust = 1.0 + wind * (0.7 + 0.7 * sin(t * 0.63 + v.pos.x * 0.0041 + v.pos.y * 0.0023));
        p.x += (sin(t * 1.6 + v.pos.x * 0.031 + v.pos.y * 0.017) * 0.7 + sin(t * 2.9 + v.pos.x * 0.07) * 0.3) * a * gust;
        p += G.fx5.zw * wind * a * (1.6 + 0.8 * sin(t * 0.9 + v.pos.x * 0.01));
        // Halme, Farne und Schilf biegen sich vor der Spielfigur weg (hohe Kronen liegen zu weit oben)
        let dp = vec2<f32>(p.x - G.fx5.x, (p.y - (G.fx5.y - 12.0)) * 1.25);
        let dl = length(dp);
        if (dl < 34.0) {
            let bend = (1.0 - smoothstep(8.0, 34.0, dl)) * min(a * 2.6, 1.0) * 8.0;
            p.x += sign(dp.x + 0.001) * bend;
            p.y += bend * 0.35;
        }
    }
    let rel = (p - G.view.xy) / G.view.zw;
    o.clip = vec4<f32>(rel.x * 2.0 - 1.0, 1.0 - rel.y * 2.0, 0.0, 1.0);
    o.uv = v.uv;
    o.col = vec4<f32>(pow(v.col.rgb, vec3<f32>(2.2)), v.col.a);
    o.ext = v.ext;
    o.prm = v.prm;
    o.world = v.pos;
    return o;
}

struct GOut {
    @location(0) alb: vec4<f32>,
    @location(1) nrm: vec4<f32>,
    @location(2) emi: vec4<f32>,
};

fn decode_n(n: vec4<f32>) -> vec2<f32> {
    return n.rg;
}

fn noise_at(p: vec2<f32>) -> vec4<f32> {
    // auf eine Texturkachel zurückfalten: in der großen Welt lägen die Texturkoordinaten sonst in
    // den Hunderten, und manche Mobil-GPUs filtern dann ungenau. Bei wiederholender Textur
    // (s_lin: Repeat) ist fract() nahtlos.
    return textureSampleLevel(t_noise, s_lin, fract(p / 256.0), 0.0);
}

fn mask_at(p: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(t_mask, s_lin, p / G.map.xy, 0.0);
}

// ---------------------------------------------------------------- Wasser
// Wellenhöhe aus drei wandernden Rauschlagen (lange Dünung, mittlere Wellen, Kräuselung)
fn wave_h(p: vec2<f32>, t: f32) -> f32 {
    let a = noise_at(p * 0.32 + vec2<f32>(t * 2.2, t * 1.1)).r;
    let b = noise_at(p * 0.75 - vec2<f32>(t * 3.6, -t * 1.9)).r;
    let c = noise_at(p * 1.9 + vec2<f32>(-t * 6.0, t * 4.5)).r;
    let h = a * 0.54 + b * 0.31 + c * 0.15;
    // Trochoidale Schärfung: breite Wellentäler, markante Kämme
    return mix(h, h * h * (1.35 - 0.35 * h), 0.55);
}

// Dünung (Runde 14): lange Wellenzüge mit dem Wind – schmale Kämme, breite Täler, leicht gebogen
// und nach einigen Längen abbrechend. Gibt Höhe (0..1) und die Steigung (px⁻¹) zurück; die
// Steigung kommt analytisch, damit das Feld nur einmal je Pixel gerechnet wird.
fn swell(p: vec2<f32>, t: f32) -> vec3<f32> {
    var d = G.fx5.zw;
    if (dot(d, d) < 0.01) { d = vec2<f32>(1.0, 0.25); }
    d = normalize(d);
    let wob = noise_at(p * 0.0045 + vec2<f32>(t * 0.013, t * 0.007)).g;
    let k = 0.045;
    let ph = dot(p, d) * k - t * 1.2 + wob * 6.0;
    let s = 0.5 + 0.5 * sin(ph);
    let sh = pow(s, 2.4);
    let dsh = 1.2 * pow(s, 1.4) * cos(ph) * k;
    let seg = smoothstep(0.22, 0.6, noise_at(p * 0.0021 + vec2<f32>(-t * 0.004, t * 0.009)).b);
    return vec3<f32>(sh * seg, d * (dsh * seg));
}

fn water(p_in: vec2<f32>) -> GOut {
    return water_s(p_in, -1.0);
}

// Wasser; `shore_in` ≥ 0: pixelgenauer Uferabstand aus dem Boden-Chunk, sonst aus der groben Maske
fn water_s(p_in: vec2<f32>, shore_in: f32) -> GOut {
    return water_x(p_in, shore_in, -1.0);
}

// Wasser mit fester Tiefe (`depth_in` ≥ 0, sonst aus der Maske), z. B. über dem Meeresgrund am
// Ende der Welt, solange das Meer abläuft bzw. zurückkehrt
fn water_x(p_in: vec2<f32>, shore_in: f32, depth_in: f32) -> GOut {
    var o: GOut;
    let hd = G.hd3.x > 0.5;
    // Pixelraster: in FullHD halbe Weltpixel, sonst ganze
    var p = floor(p_in) + 0.5;
    if (hd) { p = floor(p_in * 2.0) * 0.5 + 0.25; }
    let t = G.screen.z;
    let m = mask_at(p);
    var shore = m.r;          // 0 am Ufer → 1 weit weg (über ~64 px)
    if (shore_in >= 0.0) { shore = shore_in; }
    var depth = m.b;          // 0 flach → 1 tief
    if (depth_in >= 0.0) { depth = depth_in; }
    // Comic/Tusche (Startgebiet, hd3.z): flaches Meer in drei Tiefenbändern, Brandung als weißer Saum mit
    // Tuschkante, Schaumlinien parallel zur Küste, einzelne weiße Wellenstriche mit dunklem Schatten
    if (G.hd3.z > 0.0 && !(m.g > 0.15 && m.g < 0.5)) {
        let q = p_in;
        let shallow = G.water_a.rgb * 1.4;
        let mid = G.water_a.rgb * 0.92 + G.water_b.rgb * 0.3;
        let deep = G.water_b.rgb * 0.9;
        var pc = deep;
        let dk = max(1.0 - shore, depth);
        if (dk < 0.78) { pc = mid; }
        if (shore < 0.2) { pc = shallow; }
        // Schaumlinien: wandern langsam zur Küste
        let ring = fract(shore * 5.0 - t * 0.28);
        let rw = 0.05 * (1.0 - shore * 2.2);
        if (shore < 0.42 && ring < max(rw, 0.012)) { pc = mix(pc, G.water_c.rgb * 0.95, 0.85); }
        // Wellenstriche: je Zelle ein flacher Bogen, der auftaucht und wieder vergeht
        let cs = vec2<f32>(56.0, 30.0);
        let qd = q + vec2<f32>(t * 3.0, t * 1.2);
        let cell = floor(qd / cs);
        let hh = hash21(cell);
        let lc = qd - (cell + 0.5) * cs - (vec2<f32>(hash21(cell + 7.0), hash21(cell + 13.0)) - 0.5) * cs * 0.5;
        let vis = sin(t * 0.7 + hh * 6.283) > 0.25 && shore > 0.25;
        let arc = lc.y + lc.x * lc.x * 0.045;
        if (vis && abs(lc.x) < 6.0 + hh * 4.0) {
            if (abs(arc) < 0.7) { pc = G.water_c.rgb * 0.9; }
            else if (arc > 0.7 && arc < 1.6) { pc = pc * 0.55; }
        }
        // Brandung: weißer Saum am Ufer, außen eine Tuschkante
        if (shore < 0.07) { pc = G.water_c.rgb * 0.92; }
        if (shore >= 0.07 && shore < 0.085) { pc = vec3<f32>(0.018, 0.016, 0.026); }
        if (shore < 0.012) { pc = vec3<f32>(0.018, 0.016, 0.026); }
        if (G.sea_dark.z > 0.0) {
            let kd = smoothstep(G.sea_dark.x, G.sea_dark.y, q.x) * G.sea_dark.z;
            pc = mix(pc, pc * vec3<f32>(0.12, 0.13, 0.17), kd);
        }
        o.alb = vec4<f32>(pc, 1.0);
        o.nrm = vec4<f32>(0.5, 0.5, 0.0, 0.2);
        o.emi = vec4<f32>(0.0, 0.0, 0.0, 0.5);
        return o;
    }
    // Fluss und Teich der Startinsel (Maske grün ≈ 0,31): ruhiges, gemaltes Wasser wie im Vorbild –
    // dunkler Uferrand, heller türkiser Saum, Teal, dunkle Spiegelungen, wenige Kräuselstriche
    if (m.g > 0.15 && m.g < 0.5) {
        // HD (1.12.): weiche Verläufe statt Pixelstufen
        let refl = noise_at(p_in * 0.016 + vec2<f32>(t * 0.015, 0.0)).r;
        let rip = noise_at(vec2<f32>(p_in.x * 0.06 + t * 0.35, p_in.y * 0.11)).g;
        let shallow = G.water_a.rgb * 2.05;
        let mid = G.water_a.rgb * 1.45;
        let deep = G.water_a.rgb * 0.95 + G.water_b.rgb * 0.45;
        // Comic/Tusche (hd3.z): harte Farbstufen und eine Tuschlinie am Ufer
        let ck = G.hd3.z;
        let bw = mix(1.0, 0.08, ck);
        var pc = mix(shallow, mid, smoothstep(0.19 - 0.06 * bw, 0.19 + 0.06 * bw, shore));
        pc = mix(pc, deep, smoothstep(0.42 - 0.08 * bw, 0.42 + 0.08 * bw, shore));
        pc = pc * (1.0 - 0.26 * (1.0 - smoothstep(0.38 - 0.08 * bw, 0.38 + 0.08 * bw, refl)) * smoothstep(0.12, 0.2, shore));
        pc = mix(G.water_b.rgb * 0.55 + vec3<f32>(0.03, 0.025, 0.0), pc, smoothstep(0.045 - 0.025 * bw, 0.045 + 0.025 * bw, shore));
        pc = pc + vec3<f32>(0.06, 0.1, 0.1) * smoothstep(0.935 - 0.035 * bw, 0.935 + 0.035 * bw, rip) * smoothstep(0.08, 0.14, shore);
        pc = mix(pc, vec3<f32>(0.018, 0.016, 0.026), ck * (1.0 - smoothstep(0.022, 0.03, shore)));
        o.alb = vec4<f32>(pc, 1.0);
        o.nrm = vec4<f32>(0.5, 0.5, 0.0, 0.25);
        o.emi = vec4<f32>(0.0, 0.0, 0.0, 0.0);
        return o;
    }
    // Grundfarbe mit Tiefe: im Flachen schimmert der Grund durch, in der Tiefe wird es dunkel
    let dd = smoothstep(0.0, 1.0, max(depth, shore * 0.85));
    var c = mix(G.water_a.rgb, G.water_b.rgb, dd * (0.85 + 0.15 * dd));
    // weite See: großflächig tiefere und hellere Stellen, langsam ziehende Strömungsbänder
    let big = noise_at(p * 0.011 + vec2<f32>(t * 0.21, t * 0.08)).r;
    let band = noise_at(vec2<f32>(p.x * 0.004 + p.y * 0.002, p.y * 0.017) + vec2<f32>(t * 0.05, 0.0)).b;
    c *= 0.88 + big * 0.20 * dd + (band - 0.5) * 0.09 * dd;
    let h0 = wave_h(p, t);
    // Wellentäler dunkler, Kämme heller und smaragdgrün durchschimmernd (Subsurface Scattering)
    c *= 0.8 + h0 * 0.4;
    let sss_col = mix(G.water_a.rgb * vec3<f32>(0.78, 1.26, 1.12), G.sun_col.rgb, 0.22);
    c += sss_col * smoothstep(0.52, 0.82, h0) * (0.22 + (1.0 - dd) * 0.15);
    // Dünung: in der Tiefe und bei Wind stärker, zum Ufer hin flacher (dort brechen die Brecher)
    let sw = swell(p, t);
    let swk = (0.3 + 0.7 * dd) * (0.55 + 0.65 * G.fx2.w) * smoothstep(0.0, 0.35, shore);
    c *= 0.87 + sw.x * 0.34 * swk;
    c += sss_col * smoothstep(0.55, 0.95, sw.x) * 0.16 * swk;
    // heller Saum oben auf dem Kamm
    c += vec3<f32>(0.05, 0.07, 0.08) * smoothstep(0.82, 0.97, sw.x) * swk;
    // Kaustik nur im Flachen berechnen (Voronoi-Netz aus der Rauschtextur)
    var caust = 0.0;
    if (dd < 0.995) {
        let ca = noise_at(p * 0.7 + vec2<f32>(t * 5.0, t * 2.0)).g;
        let cb = noise_at(p * 0.55 - vec2<f32>(t * 3.5, t * 4.0)).g;
        let c_net = smoothstep(0.84, 0.965, max(ca, cb)) + smoothstep(0.88, 0.98, min(ca, cb)) * 0.55;
        caust = c_net * (1.0 - dd) * (1.0 - dd * 0.35) * G.water_b.w;
        c += mix(vec3<f32>(0.75, 0.98, 1.0), G.sun_col.rgb + vec3<f32>(0.3), 0.35) * (caust * 0.38);
    }
    // Schaumringe zum Ufer, Gischt auf hohen Kämmen nahe der Küste (nur in Ufernähe berechnen)
    let fw = G.water_c.w;
    var foam = 0.0;
    if (shore < fw * 3.2) {
        let ring = fract(shore * 6.0 - t * 0.35);
        let foam_edge = 1.0 - smoothstep(0.0, fw * 0.55, shore);
        let fn1 = noise_at(p * 1.7 + vec2<f32>(t * 2.0, 0.0)).b;
        let fn2 = noise_at(p * 2.0 + t * 7.0).b;
        if (hd) {
            let foam_ring = smoothstep(0.76, 0.92, ring) * (1.0 - smoothstep(0.0, fw * 1.6, shore)) * smoothstep(0.38, 0.62, fn1);
            let edge_lace = smoothstep(0.32, 0.52, foam_edge + (fn2 - 0.5) * 0.55);
            let crest = smoothstep(0.66, 0.78, h0) * (1.0 - smoothstep(0.0, fw * 3.0, shore)) * smoothstep(0.42, 0.62, noise_at(p * 2.6 - t * 5.0).b);
            // Brecher: helle Schaumlinie, die aufs Ufer zuläuft, dahinter ein milchiger Schwall
            let bw = fract(shore * 2.4 - t * 0.22 + fn1 * 0.12);
            let near = 1.0 - smoothstep(fw * 0.4, fw * 2.6, shore);
            let breaker = smoothstep(0.84, 0.93, bw) * (1.0 - smoothstep(0.95, 0.995, bw)) * near * smoothstep(0.3, 0.55, fn2);
            let wash = smoothstep(0.55, 0.88, bw) * (1.0 - smoothstep(0.88, 0.95, bw)) * near;
            c = mix(c, G.water_c.rgb * 0.8 + c * 0.2, wash * 0.16);
            foam = max(max(max(edge_lace, foam_ring * 0.88), crest * 0.68), breaker * 0.8);
        } else {
            let foam_ring = step(0.82, ring) * (1.0 - smoothstep(0.0, fw * 1.5, shore)) * step(0.45, fn1);
            let bw = fract(shore * 2.4 - t * 0.22 + fn1 * 0.12);
            let breaker = step(0.86, bw) * step(bw, 0.94) * (1.0 - smoothstep(fw * 0.4, fw * 2.4, shore)) * step(0.42, fn2);
            foam = max(max(step(0.4, foam_edge + (fn2 - 0.5) * 0.6), foam_ring * 0.85), breaker * 0.8);
        }
        c = mix(c, G.water_c.rgb, foam * 0.92);
    }
    // Schaumkronen auf den Kämmen der Dünung, wenn der Wind auffrischt
    let cap = smoothstep(0.86, 0.98, sw.x) * smoothstep(0.55, 0.75, noise_at(p * 1.1 + vec2<f32>(t * 1.5, -t * 0.7)).b) * smoothstep(0.3, 0.85, G.fx2.w) * swk;
    if (cap > 0.0) {
        c = mix(c, G.water_c.rgb, cap * 0.7);
        foam = max(foam, cap * 0.7);
    }
    // Normale aus dem Wellenfeld
    let e = select(1.0, 0.65, hd);
    let hx = wave_h(p + vec2<f32>(e, 0.0), t) - h0;
    let hy = wave_h(p + vec2<f32>(0.0, e), t) - h0;
    let nxy = clamp((vec2<f32>(-hx, -hy) * (9.5 / e) - sw.yz * (8.5 * swk)) * G.water_a.w, vec2<f32>(-0.68), vec2<f32>(0.68));
    var em = vec3<f32>(caust * 0.07);
    var spec = select(0.78, 0.18, foam > 0.5);
    if (hd) {
        // Spiegelung des Himmels nach Fresnel: flach blickend und an Wellenflanken stärker
        let n = vec3<f32>(nxy, sqrt(max(0.0, 1.0 - dot(nxy, nxy))));
        let v = normalize(vec3<f32>(0.0, 0.55, 0.85));
        let r = reflect(-v, n);
        let horizon = G.fog.rgb * 1.15 + G.ambient.rgb * 0.42 + G.sun_col.rgb * 0.12;
        let zenith = G.ambient.rgb * 1.35 + G.sun_col.rgb * 0.08;
        var sky = mix(horizon, zenith, clamp(r.z, 0.0, 1.0));
        // ziehende Wolken spiegeln sich (dasselbe Feld wie die Wolkenschatten, von den Wellen verzerrt)
        let wq = (p + nxy * 26.0) * 0.00042 + vec2<f32>(t * 0.0062 + 0.21, t * 0.0024 + 0.43);
        let cl = textureSampleLevel(t_noise, s_lin, fract(wq), 0.0).r * 0.72 + textureSampleLevel(t_noise, s_lin, fract(wq * 2.7), 0.0).b * 0.34;
        let cov = G.fx6.x;
        sky = mix(sky, G.fog.rgb * 1.4 + G.ambient.rgb * 0.7 + G.sun_col.rgb * 0.1, smoothstep(0.58 - cov * 0.25, 0.85 - cov * 0.25, cl) * 0.55);
        // Startinsel: der helle, graue Morgenhimmel spiegelt sich blau und schwächer (`sea_dark.w`)
        sky = mix(sky, sky * vec3<f32>(0.42, 0.62, 1.0), G.sea_dark.w);
        let fres = 0.05 + 0.95 * pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 5.0);
        em += sky * clamp(fres * 1.85 + 0.05, 0.0, 0.52 - 0.2 * G.sea_dark.w) * (1.0 - foam * 0.85);
        spec = mix(0.98, 0.22, foam);
    } else {
        // Glitzern (Pixelstil)
        let gl = noise_at(p * 1.3 + vec2<f32>(t * 9.0, t * 6.0)).a;
        let glint = step(0.985, gl) * (0.5 + 0.5 * sin(t * 6.0 + p.x));
        em += G.water_c.rgb * glint * 0.8;
    }
    // Startgebiet: nach Osten (zu La Isla Oscura) wird das Meer fast schwarz
    if (G.sea_dark.z > 0.0) {
        let kd = smoothstep(G.sea_dark.x, G.sea_dark.y, p.x) * G.sea_dark.z;
        c = mix(c, c * vec3<f32>(0.09, 0.1, 0.13), kd);
        em = em * (1.0 - kd * 0.85);
    }
    o.alb = vec4<f32>(c, 1.0);
    o.nrm = vec4<f32>(nxy * 0.5 + 0.5, 0.0, spec);
    // Alpha 0,5 im Leuchtpuffer kennzeichnet die Wasseroberfläche für den Licht-Pass (Glitzern)
    o.emi = vec4<f32>(em, 0.5);
    return o;
}

// ---------------------------------------------------------------- Gezeiten am Ende der Welt
// Das Meer läuft über den Rand der Welt leer bzw. kehrt zurück (`G.fx7` Rechteck des Meeresgrunds,
// `G.fx8.x` Lage der Wasserkante auf der Achse Nordwest 0 → Südost 1). Rückgabe > 0: Tiefe unter
// der Kante (1 ≈ 1000 px dahinter), < 0: schon trocken; außerhalb des Rechtecks −99.
fn tide_depth(p: vec2<f32>) -> f32 {
    let r = G.fx7;
    if (G.fx8.y < 0.5 || p.x < r.x || p.y < r.y || p.x > r.z || p.y > r.w) { return -99.0; }
    let u = ((p.x - r.x) / (r.z - r.x) + (p.y - r.y) / (r.w - r.y)) * 0.5;
    // die Kante buchtet sich aus (grob) und franst aus (fein)
    let n1 = noise_at(p * 0.0019 + vec2<f32>(0.37, 0.71)).r;
    let n2 = noise_at(p * 0.012 + vec2<f32>(7.0, 3.0)).g;
    let ord = u + (n1 - 0.5) * 0.05 + (n2 - 0.5) * 0.016;
    return (ord - G.fx8.x) * 9.0;
}

// ---------------------------------------------------------------- Abgrund mit Tiefenebenen
fn abyss(p_in: vec2<f32>) -> GOut {
    var o: GOut;
    let p = floor(p_in) + 0.5;
    let t = G.screen.z;
    let cam = G.view.xy + G.view.zw * 0.5;
    var c = vec3<f32>(0.0);
    var em = vec3<f32>(0.0);
    let fogc = G.fog.rgb;
    // drei Felsebenen, je tiefer desto langsamer (Parallaxe) und nebliger
    for (var i = 0; i < 3; i = i + 1) {
        let k = 0.78 - f32(i) * 0.2;
        let q = cam + (p - cam) * k + vec2<f32>(0.0, f32(i) * 90.0);
        let n = noise_at(q * (0.35 + f32(i) * 0.1)).r;
        let rock = smoothstep(0.55, 0.62, n);
        let depthf = f32(i + 1) / 3.0;
        let rc = mix(vec3<f32>(0.10, 0.08, 0.11), fogc * 0.35, depthf);
        c = mix(c, rc, rock * (1.0 - f32(i) * 0.2));
    }
    // aufsteigender Nebel und Glut
    let mist = noise_at(p * 0.4 + vec2<f32>(0.0, t * 9.0)).r;
    em += fogc * (0.08 + mist * 0.18) * G.map.w;
    let spark = step(0.992, noise_at(floor(p / 2.0) * 2.0 * 0.9 + vec2<f32>(0.0, t * 40.0)).a);
    em += vec3<f32>(1.0, 0.45, 0.2) * spark * 0.8;
    o.alb = vec4<f32>(c, 1.0);
    o.nrm = vec4<f32>(0.5, 0.5, 0.0, 0.0);
    o.emi = vec4<f32>(em, 0.875);
    return o;
}

fn sample_sprite(uv: vec2<f32>, layer: u32, chunk: bool) -> vec4<f32> {
    if (chunk) {
        return textureSampleLevel(t_ccol, s_near, uv, i32(layer), 0.0);
    }
    return textureSampleLevel(t_acol, s_near, uv, i32(layer), 0.0);
}
fn nrm_texel(uv: vec2<f32>, layer: u32, chunk: bool) -> vec4<f32> {
    if (chunk) {
        return textureSampleLevel(t_cnrm, s_near, uv, i32(layer), 0.0);
    }
    return textureSampleLevel(t_anrm, s_near, uv, i32(layer), 0.0);
}
fn sample_nrm(uv: vec2<f32>, layer: u32, chunk: bool) -> vec4<f32> {
    if (G.hd3.x < 0.5) {
        return nrm_texel(uv, layer, chunk);
    }
    // FullHD: Neigung weich zwischen den Kunstpixeln (eigene Hermite-Mischung, WebGL erlaubt
    // nur einen Sampler je Textur); Höhe und Glanz bleiben pixelgenau aus dem nächsten Ecktexel
    var dim = vec2<f32>(textureDimensions(t_anrm).xy);
    if (chunk) {
        dim = vec2<f32>(textureDimensions(t_cnrm).xy);
    }
    let px = uv * dim - 0.5;
    let fr = fract(px);
    // Bodenstücke liegen je in einer eigenen Ebene: am Rand nicht auf die Gegenseite greifen
    let lo = 0.5 / dim;
    let hi = 1.0 - lo;
    let b = clamp((floor(px) + 0.5) / dim, lo, hi);
    let d = 1.0 / dim;
    let b1 = clamp(b + d, lo, hi);
    let t00 = nrm_texel(b, layer, chunk);
    let t10 = nrm_texel(vec2<f32>(b1.x, b.y), layer, chunk);
    let t01 = nrm_texel(vec2<f32>(b.x, b1.y), layer, chunk);
    let t11 = nrm_texel(b1, layer, chunk);
    let s = fr * fr * (3.0 - 2.0 * fr);
    let n = mix(mix(t00.rg, t10.rg, s.x), mix(t01.rg, t11.rg, s.x), s.y);
    let cx = select(t00, t10, fr.x >= 0.5);
    let cy = select(t01, t11, fr.x >= 0.5);
    let c = select(cx, cy, fr.y >= 0.5);
    return vec4<f32>(n, c.b, c.a);
}

// HD-Sprites (Flag 16, 2 Texel je Weltpixel): eigene bilineare Mischung (WebGL erlaubt nur einen
// Sampler je Textur). Deckung weich aus den vier Nachbartexeln; Farbe, Normale und Höhe nur aus den
// deckenden, so bleibt der Rand sauber und ohne Pixeltreppen.
struct HdTex {
    c: vec4<f32>,
    n: vec4<f32>,
}
fn smooth_tex(uv: vec2<f32>, layer: u32) -> HdTex {
    let dim = vec2<f32>(textureDimensions(t_acol).xy);
    let px = uv * dim - 0.5;
    let fr = fract(px);
    let b = (floor(px) + 0.5) / dim;
    let d = 1.0 / dim;
    let l = i32(layer);
    let b10 = b + vec2<f32>(d.x, 0.0);
    let b01 = b + vec2<f32>(0.0, d.y);
    let b11 = b + d;
    let c00 = textureSampleLevel(t_acol, s_near, b, l, 0.0);
    let c10 = textureSampleLevel(t_acol, s_near, b10, l, 0.0);
    let c01 = textureSampleLevel(t_acol, s_near, b01, l, 0.0);
    let c11 = textureSampleLevel(t_acol, s_near, b11, l, 0.0);
    let w = vec4<f32>((1.0 - fr.x) * (1.0 - fr.y), fr.x * (1.0 - fr.y), (1.0 - fr.x) * fr.y, fr.x * fr.y);
    let wo = w * step(vec4<f32>(0.45), vec4<f32>(c00.a, c10.a, c01.a, c11.a));
    let cov = wo.x + wo.y + wo.z + wo.w;
    var o: HdTex;
    if (cov < 0.5) {
        o.c = vec4<f32>(0.0);
        o.n = vec4<f32>(0.5, 0.5, 0.0, 0.0);
        return o;
    }
    o.c = (c00 * wo.x + c10 * wo.y + c01 * wo.z + c11 * wo.w) / cov;
    o.n = (textureSampleLevel(t_anrm, s_near, b, l, 0.0) * wo.x + textureSampleLevel(t_anrm, s_near, b10, l, 0.0) * wo.y
        + textureSampleLevel(t_anrm, s_near, b01, l, 0.0) * wo.z + textureSampleLevel(t_anrm, s_near, b11, l, 0.0) * wo.w) / cov;
    return o;
}
// Weicher Boden (Startgebiet, Flag 16 am Chunk): Farbe bilinear, solange alle vier Texel Boden sind
// (Wasser und Abgrund tragen ihre Art in der Normalen-Textur und bleiben pixelgenau)
fn smooth_chunk(uv: vec2<f32>, layer: u32) -> vec4<f32> {
    let dim = vec2<f32>(textureDimensions(t_ccol).xy);
    let px = uv * dim - 0.5;
    let fr = fract(px);
    let lo = 0.5 / dim;
    let hi = 1.0 - lo;
    let b = clamp((floor(px) + 0.5) / dim, lo, hi);
    let b1 = clamp(b + 1.0 / dim, lo, hi);
    let l = i32(layer);
    let c00 = textureSampleLevel(t_ccol, s_near, b, l, 0.0);
    let c10 = textureSampleLevel(t_ccol, s_near, vec2<f32>(b1.x, b.y), l, 0.0);
    let c01 = textureSampleLevel(t_ccol, s_near, vec2<f32>(b.x, b1.y), l, 0.0);
    let c11 = textureSampleLevel(t_ccol, s_near, b1, l, 0.0);
    if (min(min(c00.a, c10.a), min(c01.a, c11.a)) < 0.45) {
        return textureSampleLevel(t_ccol, s_near, uv, l, 0.0);
    }
    return mix(mix(c00, c10, fr.x), mix(c01, c11, fr.x), fr.y);
}

/// Comic-Boden: feine Struktur je Bodenart (aus dem Farbton geschätzt), in Weltpixeln verankert
fn comic_ground_detail(rgb: vec3<f32>, p: vec2<f32>) -> vec3<f32> {
    let lum = luma(rgb);
    let grass = rgb.g > rgb.r * 1.04 && rgb.g > rgb.b * 1.15;
    let dirt = !grass && rgb.r > rgb.b * 1.25;
    var o = rgb;
    if (grass) {
        // Halme: je Zelle 3 × 4 px ein schräger Strich, unten dunkel, oben hell
        let cs = vec2<f32>(3.0, 4.0);
        let cell = floor(p / cs);
        let f = p / cs - cell;
        let h = hash21(cell * 1.7 + vec2<f32>(3.1, 7.9));
        let x0 = 0.2 + h * 0.6 + (f.y - 0.5) * (hash21(cell + 5.0) - 0.5) * 0.6;
        let on = abs(f.x - x0) < 0.12 && f.y > 0.15 + h * 0.3;
        if (on && h > 0.25) {
            o = mix(o * 0.62, o * 1.28, smoothstep(0.9, 0.3, f.y));
        }
        // feines Wogen
        o *= 0.94 + noise_at(p * 0.09).g * 0.12;
    } else if (dirt) {
        // Körnung, kleine Steinchen mit Lichtkante, feine Risse
        let g = hash21(floor(p * 1.0));
        o *= 0.93 + g * 0.1;
        let cell = floor(p / 5.0);
        let hc = hash21(cell + vec2<f32>(11.0, 4.0));
        let pc = (cell + 0.25 + vec2<f32>(hc, hash21(cell + 9.0)) * 0.5) * 5.0;
        let d = length(p - pc);
        if (hc > 0.76 && d < 1.1) {
            o = o * 1.25 + vec3<f32>(0.02);
        } else if (hc > 0.76 && d < 1.7 && p.y > pc.y) {
            o *= 0.6;
        }
        let cr = noise_at(p * 0.05).r;
        if (abs(cr - 0.5) < 0.012) {
            o *= 0.55;
        }
    } else {
        // Sand und Fels: Korn und feine Adern
        o *= 0.95 + hash21(floor(p * 1.5)) * 0.08;
        let vn2 = noise_at(p * 0.04 + vec2<f32>(7.0, 3.0)).b;
        if (abs(vn2 - 0.5) < 0.01 && lum < 0.35) {
            o *= 0.6;
        }
    }
    return o;
}

@fragment
fn fs_gbuf(v: VOut) -> GOut {
    var o: GOut;
    let mode = v.ext.y;
    let flags = v.ext.w;
    if (mode == 3u) {
        if (mask_at(v.world).g > 0.5) {
            return abyss(v.world);
        }
        // Ende der Welt, solange das Meer abläuft bzw. zurückkehrt: Ersatzwasser (noch kein
        // Boden-Chunk) mit der Tiefe hinter der Wasserkante statt Uferschaum aus der Maske
        let td = tide_depth(v.world);
        if (td > -90.0) {
            return water_x(v.world, clamp(td * 16.0, 0.3, 1.0), clamp(td * 1.2, 0.0, 1.0));
        }
        return water(v.world);
    }
    if (mode == 4u) {
        return abyss(v.world);
    }
    if (mode == 2u) {
        // Fläche
        o.alb = vec4<f32>(v.col.rgb, 1.0);
        o.nrm = vec4<f32>(0.5, 0.5, clamp(v.prm.x / 510.0, 0.0, 1.0), 0.0);
        var e = vec3<f32>(0.0);
        if ((flags & 4u) != 0u) { e = v.col.rgb; }
        o.emi = vec4<f32>(e, 1.0);
        return o;
    }
    let chunk = mode == 1u;
    // Krone ausblenden (Schachbrett-Dither), wenn der Spieler dahinter steht
    if ((flags & 32u) != 0u && v.uv.y < v.prm.y) {
        let q = vec2<i32>(floor(v.clip.xy));
        if (((q.x + q.y) & 1) == 0 || (q.y & 1) == 0) { discard; }
    }
    var uv = v.uv;
    if ((flags & 64u) != 0u) {
        // Wasserspiegelung: pixelgenaue Wellenverzerrung direkt im Shader (statt 24 CPU-Streifen)
        let t = G.screen.z;
        let wob = sin(v.world.y * 0.11 + t * 2.1 + v.world.x * 0.025) * 1.65
            + (noise_at(v.world * 0.62 + vec2<f32>(t * 3.1, -t * 1.8)).r - 0.5) * 2.4;
        uv.x -= wob / 2048.0;
        if (uv.x < v.prm.x || uv.x > v.prm.y) { discard; }
    }
    let hd = (flags & 16u) != 0u;
    var c: vec4<f32>;
    var hn = vec4<f32>(0.5, 0.5, 0.0, 0.0);
    if (hd && !chunk) {
        let hs = smooth_tex(uv, v.ext.x);
        c = hs.c;
        hn = hs.n;
    } else if (hd) {
        c = smooth_chunk(uv, v.ext.x);
    } else {
        c = sample_sprite(uv, v.ext.x, chunk);
    }
    if (chunk && c.a < 0.45) {
        // Wasser und Abgrund im Boden-Chunk: Art und Uferabstand stehen in der Normalen-Textur
        let wn = nrm_texel(uv, v.ext.x, true);
        if (wn.a > 0.75) {
            return water_s(v.world, wn.b);
        }
        if (wn.a > 0.1) {
            return abyss(v.world);
        }
        discard;
    }
    if (c.a < 0.45) {
        // Umriss beim Fokus: Nachbarpixel prüfen
        if ((flags & 2u) != 0u) {
            let ts = 1.0 / vec2<f32>(textureDimensions(t_acol).xy);
            let a = sample_sprite(uv + vec2<f32>(ts.x, 0.0), v.ext.x, false).a
                + sample_sprite(uv - vec2<f32>(ts.x, 0.0), v.ext.x, false).a
                + sample_sprite(uv + vec2<f32>(0.0, ts.y), v.ext.x, false).a
                + sample_sprite(uv - vec2<f32>(0.0, ts.y), v.ext.x, false).a;
            if (a > 0.4) {
                o.alb = vec4<f32>(1.0, 0.95, 0.8, 1.0);
                o.nrm = vec4<f32>(0.5, 0.5, clamp(v.prm.x / 510.0, 0.0, 1.0), 0.0);
                o.emi = vec4<f32>(0.9, 0.8, 0.55, 1.0);
                return o;
            }
        }
        discard;
    }
    var n = hn;
    if (!hd || chunk) {
        n = sample_nrm(uv, v.ext.x, chunk);
    }
    if (G.hd3.x > 0.5) {
        if (chunk) {
            // FullHD: feine Bodenstruktur (Körnung, kleine Unebenheiten) in der Normale, ortsfest in der Welt
            let fq = noise_at(v.world * 0.73 + vec2<f32>(13.0, 7.0));
            n = vec4<f32>(clamp(n.rg + (fq.rb - vec2<f32>(0.5)) * 0.11, vec2<f32>(0.02), vec2<f32>(0.98)), n.b, n.a);
        } else if (n.b > 0.02) {
            // FullHD: dezente Material-Mikrostruktur auf Felsen, Mauern, Stämmen und Schiffsrümpfen
            let fq = noise_at(uv * 512.0 + vec2<f32>(5.0, 11.0));
            n = vec4<f32>(clamp(n.rg + (fq.rg - vec2<f32>(0.5)) * 0.055, vec2<f32>(0.02), vec2<f32>(0.98)), n.b, n.a);
        }
    }
    // FullHD: Relief aus der Bodentextur (Realismus 27.11.). Fugen, Ritzen und Spalten sind dunkler als ihre
    // Umgebung: sie werden tiefer, schmutziger und schattiger; Steinoberseiten heben sich ab, und die Neigung
    // folgt dem Helligkeitsgefälle, so streift Fackel- und Sonnenlicht über jeden Stein.
    var cav = 0.0;
    if (chunk && G.hd3.x > 0.5) {
        let td = 1.0 / vec2<f32>(textureDimensions(t_ccol).xy);
        let lc = luma(c.rgb);
        let lx1 = luma(sample_sprite(uv + vec2<f32>(td.x, 0.0), v.ext.x, true).rgb);
        let lx0 = luma(sample_sprite(uv - vec2<f32>(td.x, 0.0), v.ext.x, true).rgb);
        let ly1 = luma(sample_sprite(uv + vec2<f32>(0.0, td.y), v.ext.x, true).rgb);
        let ly0 = luma(sample_sprite(uv - vec2<f32>(0.0, td.y), v.ext.x, true).rgb);
        let d2 = td * 2.0;
        let lr = (luma(sample_sprite(uv + d2, v.ext.x, true).rgb) + luma(sample_sprite(uv - d2, v.ext.x, true).rgb)
            + luma(sample_sprite(uv + vec2<f32>(d2.x, -d2.y), v.ext.x, true).rgb) + luma(sample_sprite(uv + vec2<f32>(-d2.x, d2.y), v.ext.x, true).rgb)) * 0.25;
        let mean = max((lx0 + lx1 + ly0 + ly1) * 0.125 + lr * 0.5, 0.03);
        cav = clamp((mean - lc) / mean, -1.0, 1.0);
        let g = vec2<f32>(lx1 - lx0, ly1 - ly0) / mean;
        n = vec4<f32>(clamp(n.rg - g * 0.16, vec2<f32>(0.02), vec2<f32>(0.98)), n.b, n.a + smoothstep(0.05, 0.3, -cav) * 0.05);
    }
    var rgb = c.rgb * v.col.rgb;
    if (chunk && hd && G.hd3.z > 0.0 && c.a > 0.995) {
        // Comic-Boden (Startgebiet): Feinstruktur in Bildschirmauflösung je nach Bodenart – Halme im Gras,
        // Körnung und Risse in Erde, Korn im Sand, Adern im Fels; feste Weltlage, kein Speicher
        rgb = comic_ground_detail(rgb, v.world);
    }
    var glow = vec3<f32>(0.0);
    if (c.a < 0.995) {
        // Alpha 0.5..0.99 kodiert Leuchtstärke
        glow = rgb * (c.a - 0.5) * 4.0;
        if (chunk) {
            // Glut in Fugen und Lava lebt: die Helligkeit wandert langsam durch die Risse
            let tg = G.screen.z;
            let fl = noise_at(v.world * 0.045 + vec2<f32>(tg * 0.09, -tg * 0.06)).r;
            let fl2 = noise_at(v.world * 0.13 - vec2<f32>(tg * 0.21, tg * 0.05)).b;
            glow *= 0.45 + 1.1 * smoothstep(0.2, 0.85, fl * 0.7 + fl2 * 0.4);
        }
    }
    if ((flags & 1u) != 0u) {
        rgb = mix(rgb, vec3<f32>(1.0, 0.95, 0.9), 0.75);
        glow += vec3<f32>(0.6, 0.5, 0.45);
    }
    if ((flags & 4u) != 0u) {
        glow += rgb * 0.9;
    }
    if ((flags & 8u) != 0u) {
        // Geisterhaft: dunkel, leuchtend kalt
        glow += vec3<f32>(0.2, 0.55, 0.5) * luma(rgb);
        rgb *= 0.4;
    }
    if (chunk && G.hd3.x > 0.5) {
        // großflächige Abwechslung im Boden (Verfärbungen, Erdflecken, kühle und warme Stellen),
        // damit sich die Muster nicht sichtbar wiederholen
        let m1 = noise_at(v.world * 0.018).b;
        let m2 = noise_at(v.world * 0.061 + vec2<f32>(31.0, 17.0)).r;
        rgb *= 0.84 + m1 * 0.3 + (m2 - 0.5) * 0.1;
        rgb *= mix(vec3<f32>(1.05, 1.0, 0.93), vec3<f32>(0.95, 1.0, 1.06), smoothstep(0.3, 0.7, m2));
        // Fugen dunkel und erdig-schmutzig, Kanten der Steine abgetreten heller
        let joint = smoothstep(0.04, 0.35, cav);
        let top = smoothstep(0.04, 0.3, -cav);
        rgb *= (1.0 - joint * 0.42) * (1.0 + top * 0.1);
        rgb = mix(rgb, rgb * vec3<f32>(0.8, 0.84, 0.76), joint * 0.5);
    }
    if (chunk) {
        // Wind streicht über Gras und Moos: helle Bänder ziehen in Windrichtung über grüne Flächen,
        // in Böenfeldern stärker (Leben im Bild, ohne dass sich ein Sprite bewegt)
        // Grünanteil relativ zur Helligkeit (die Textur ist linear: dunkles Gras hätte sonst kaum Grün)
        let green = clamp((rgb.g - max(rgb.r, rgb.b) * 0.92) / max(luma(rgb), 0.02) * 1.6, 0.0, 1.0);
        if (green > 0.02) {
            var wd = G.fx5.zw;
            if (dot(wd, wd) < 0.01) { wd = vec2<f32>(1.0, 0.25); }
            wd = normalize(wd);
            let tw = G.screen.z;
            let gust = noise_at(v.world * 0.006 - wd * (tw * 0.05)).b;
            let ph = dot(v.world, wd) * 0.021 - tw * (0.9 + G.fx2.w * 1.6) + gust * 9.0;
            let band = smoothstep(0.55, 1.0, sin(ph) * 0.5 + 0.5) * smoothstep(0.35, 0.7, gust);
            rgb *= 1.0 + band * 0.24 * green * (0.5 + G.fx2.w);
            // Grashalme (Grafik-Ausbau 15.11.): je 3-px-Zelle höchstens ein Halm. Der Fuß liegt in der
            // Zelle, der Halm ragt nach oben (im Bild −y), biegt sich im Wind und läuft spitz zu; in
            // FullHD feiner als ein Weltpixel, sonst genau ein Pixel breit. Halme weiter unten stehen davor.
            let hdq = G.hd3.x > 0.5;
            let clump = smoothstep(0.32, 0.72, noise_at(v.world * 0.021 + vec2<f32>(7.0, 3.0)).r);
            let dens = green * (0.22 + 0.58 * clump);
            let sway = band * 0.9 + sin(tw * 1.9 + v.world.x * 0.05) * 0.12;
            let cell0 = floor(v.world / 3.0);
            var cov = 0.0;
            var tip = 0.0;
            var lean_hit = 0.0;
            for (var j = 0; j < 3; j = j + 1) {
                for (var i = -1; i <= 1; i = i + 1) {
                    let c = cell0 + vec2<f32>(f32(i), f32(j));
                    // zurückgefaltet: der Sinus im Hash verliert bei großen Weltkoordinaten an Genauigkeit
                    let cm = c - 256.0 * floor(c / 256.0);
                    let h1 = hash21(cm + vec2<f32>(0.37, 11.1));
                    if (h1 > dens) { continue; }
                    let h2 = hash21(cm * 1.71 + vec2<f32>(5.3, 0.9));
                    let h3 = hash21(cm * 0.83 + vec2<f32>(2.2, 7.7));
                    let root = (c + vec2<f32>(h2, h3)) * 3.0;
                    let len = 2.5 + (h1 / max(dens, 0.001)) * 4.5;
                    let s = root.y - v.world.y;
                    if (s < 0.0 || s > len) { continue; }
                    let k = s / len;
                    let lean = (h2 - 0.5) * 1.1 + wd.x * sway * 1.4;
                    let xc = root.x + lean * len * k * k;
                    let wdt = select(1.05, 0.62, hdq) * (1.0 - k * 0.55);
                    if (abs(v.world.x - xc) < wdt * 0.5) {
                        cov = 1.0;
                        tip = k;
                        lean_hit = lean;
                    }
                }
            }
            if (cov > 0.0) {
                // Halm: Fuß dunkel, Spitze hell und etwas gelblicher; die Normale steht fast aufrecht
                rgb = rgb * mix(0.72, 1.34, tip) * mix(vec3<f32>(1.0), vec3<f32>(1.06, 1.08, 0.86), tip);
                n = vec4<f32>(clamp(lean_hit * 0.45, -0.6, 0.6) * 0.5 + 0.5, 0.65, n.b, max(n.a, 0.12));
            } else {
                // Boden zwischen den Halmen etwas dunkler (Halmschatten)
                rgb *= 1.0 - 0.1 * dens;
            }
        }
    }
    if (chunk && G.fx8.y > 0.5) {
        let td = tide_depth(v.world);
        if (td > -90.0) {
            if (td > 0.0) {
                // über dem Grund steht noch (bzw. schon) Wasser: an der Kante flach und
                // durchscheinend mit Schaumsaum und Brechern, dahinter tief
                var w = water_x(v.world, clamp(td * 16.0, 0.0, 1.0), clamp(td * 1.2, 0.0, 1.0));
                let clear = 1.0 - smoothstep(0.0, 0.3, td);
                w.alb = vec4<f32>(mix(w.alb.rgb, rgb * vec3<f32>(0.62, 0.78, 0.84), clear * 0.55), 1.0);
                return w;
            }
            // gerade trockengefallen: dunkler, nass glänzender Grund; in Senken bleiben Pfützen
            let wet = 1.0 - smoothstep(0.0, 1.2, -td);
            let pud = noise_at(v.world * 0.0085 + vec2<f32>(3.1, 9.2)).b + (noise_at(v.world * 0.05).r - 0.5) * 0.08;
            if (pud > 0.7) {
                // Pfütze: flaches, klares Wasser über dem Grund, der Himmel spiegelt sich schwach
                var w = water_x(v.world, clamp((pud - 0.7) * 5.0, 0.0, 0.5), 0.0);
                let k = smoothstep(0.7, 0.73, pud);
                let sky = G.ambient.rgb * 0.22 + G.fog.rgb * 0.3;
                w.alb = vec4<f32>(mix(rgb * 0.62, mix(w.alb.rgb, rgb * 0.7 + sky, 0.6), k), 1.0);
                return w;
            }
            rgb *= 1.0 - 0.34 * wet;
            n = vec4<f32>(n.rg, n.b, max(n.a, wet * 0.78));
        }
    }
    if ((flags & 64u) != 0u) {
        // Spiegelung: die Wasseroberfläche bleibt, das Bild schimmert wellig gebrochen hindurch
        var w = water(v.world);
        let wn = w.nrm.rg * 2.0 - 1.0;
        let ripple = 1.0 - clamp(length(wn) * 0.45, 0.0, 0.35);
        let k = v.col.a * 0.86 * ripple;
        w.alb = vec4<f32>(mix(w.alb.rgb, rgb * vec3<f32>(0.88, 0.95, 1.02), k), 1.0);
        w.emi = vec4<f32>(w.emi.rgb * (1.0 - k * 0.55) + glow * 0.75, 0.5);
        return w;
    }
    let elev = n.b * 510.0 + v.prm.x;
    o.alb = vec4<f32>(rgb, 1.0);
    o.nrm = vec4<f32>(n.rg, clamp(elev / 510.0, 0.0, 1.0), n.a);
    // Alpha im Leuchtpuffer: 1 = Sprite (kann Effekte verdecken), 0,98 = Laub (schwingt im Wind:
    // Lichtflecken unter Kronen), 0,96 = Spielfigur (Randlicht), 0,875 = Boden-Chunk, 0,5 = Wasser
    var kind = select(1.0, 0.875, chunk);
    if (!chunk && v.ext.z > 0u) { kind = 0.98; }
    if ((flags & 128u) != 0u) { kind = 0.96; }
    o.emi = vec4<f32>(glow * v.col.a, kind);
    return o;
}

// Schatten/Abziehbilder: nur Farbe abdunkeln (Mischung), Normale und Höhe bleiben.
@fragment
fn fs_decal(v: VOut) -> GOut {
    var a = v.col.a;
    if (v.ext.y == 6u) {
        let d = length(v.uv * 2.0 - 1.0);
        a *= 1.0 - smoothstep(0.55, 1.0, d);
        if (G.hd3.x < 0.5) {
            a = floor(a * 4.0 + hash21(floor(v.world)) * 0.9) / 4.0;
        }
    } else if (v.ext.y == 0u) {
        let c = textureSampleLevel(t_acol, s_near, v.uv, i32(v.ext.x), 0.0);
        a *= step(0.45, c.a);
    }
    // nur die Farbe: Normale und Leuchten mit Alpha 0 (gleiche Mischung für alle Ziele, siehe render.rs)
    var o: GOut;
    o.alb = vec4<f32>(v.col.rgb, a);
    o.nrm = vec4<f32>(0.0);
    o.emi = vec4<f32>(0.0);
    return o;
}

// ---------------------------------------------------------------- Überlagerung (nach dem Licht)
@fragment
fn fs_overlay(v: VOut) -> @location(0) vec4<f32> {
    let mode = v.ext.y;
    if (mode == 5u) {
        // Nebelbank: vor der Texturabfrage zwischen Pixel- und FullHD-Modus verzweigen (keine doppelten Abfragen).
        // prm.x = Parallaxe: höhere Lagen ziehen mit der Kamera mit (Tiefe zwischen den Lagen)
        let t = G.screen.z;
        let wpos = v.world + (G.view.xy + G.view.zw * 0.5) * v.prm.x;
        let e = min(min(v.uv.x, 1.0 - v.uv.x), min(v.uv.y, 1.0 - v.uv.y));
        let edge = smoothstep(0.0, 0.28, e);
        var a = 0.0;
        if (G.hd3.x < 0.5) {
            let p = floor(wpos);
            let n = noise_at(p * 0.25 + vec2<f32>(t * v.prm.y, t * v.prm.y * 0.3)).r;
            let n2 = noise_at(p * 0.12 - vec2<f32>(t * v.prm.y * 0.6, 0.0)).b;
            a = smoothstep(0.35, 0.85, n * 0.6 + n2 * 0.5) * v.col.a * edge;
            a = floor(a * 6.0 + hash21(p) * 0.8) / 6.0;
        } else {
            let pf = wpos * 0.5;
            let n = noise_at(pf * 0.25 + vec2<f32>(t * v.prm.y, t * v.prm.y * 0.3)).r;
            let n2 = noise_at(pf * 0.12 - vec2<f32>(t * v.prm.y * 0.6, 0.0)).b;
            // dritte Lage aus dem weichen Rauschkanal (der Worley-Kanal g zeichnete ein Liniennetz)
            let n3 = noise_at(pf * 0.52 + vec2<f32>(-t * v.prm.y * 0.35 + 17.0, t * v.prm.y * 0.45 + 5.0)).b;
            a = smoothstep(0.33, 0.86, n * 0.52 + n2 * 0.42 + n3 * 0.22) * v.col.a * edge * 0.84;
        }
        // Tiefe statt Schleier: um die Spielfigur (Bildmitte) lichtet sich der Nebel, zur Ferne (oben) und
        // zu den Rändern verdichtet er sich. Die Farbe folgt dem Licht der Zone (nachts dunkler), so
        // liegt kein milchiger Film über dunklen Szenen.
        let suv = (v.world - G.view.xy) / G.view.zw;
        // nach unten (zur Kamera hin) lichter als zur Ferne
        let dc = (suv - vec2<f32>(0.5, 0.54)) * vec2<f32>(1.0, select(1.2, 0.6, suv.y > 0.54));
        let dens = mix(0.2, 1.0, clamp(smoothstep(0.1, 0.62, length(dc)) * 0.75 + smoothstep(0.7, 0.0, suv.y) * 0.5, 0.0, 1.0));
        a *= dens;
        let lit = clamp(luma(G.ambient.rgb) * 1.15 + luma(G.sun_col.rgb) * 0.5, 0.22, 1.0);
        return vec4<f32>(v.col.rgb * lit * a, a);
    }
    if (mode == 6u) {
        let d = length(v.uv * 2.0 - 1.0);
        var a = (1.0 - smoothstep(0.0, 1.0, d));
        a = a * a * v.col.a;
        return vec4<f32>(v.col.rgb * a, a);
    }
    if (mode == 2u) {
        return vec4<f32>(v.col.rgb * v.col.a, v.col.a);
    }
    if (mode == 10u) {
        // PixelFX-Effekt (Licht über Transparenz als Deckkraft, vormultipliziert gemischt)
        let c = textureSampleLevel(t_acol, s_near, v.uv, i32(v.ext.x), 0.0);
        var a = c.a * v.col.a;
        if (a < 0.004) { discard; }
        // Verdeckung: steht hier etwas Aufrechtes (Figur, Mauer, Requisit), dessen Bodenzeile vor dem
        // Fuß des Effekts liegt (prm.x), liegt der Effekt dahinter. Boden und Wasser verdecken nie.
        let ip = vec2<i32>(floor(v.clip.xy));
        if (textureLoad(t_ge, ip, 0).a > 0.95) {
            let e = textureLoad(t_gn, ip, 0).b * 510.0;
            a *= 1.0 - smoothstep(v.prm.x + 1.0, v.prm.x + 7.0, v.world.y + e) * smoothstep(2.0, 6.0, e);
            if (a < 0.004) { discard; }
        }
        return vec4<f32>(c.rgb * v.col.rgb * v.prm.y * a, a);
    }
    if (mode == 11u) {
        // Silhouette der Spielfigur hinter Verdeckern (Bäume, Mauern, Dächer): nur wo etwas
        // Aufrechtes vor ihrem Fuß (prm.x) steht, als kühler, halb durchsichtiger Umriss
        let c = textureSampleLevel(t_acol, s_near, v.uv, i32(v.ext.x), 0.0);
        if (c.a < 0.45) { discard; }
        let ip = vec2<i32>(floor(v.clip.xy));
        let ek = textureLoad(t_ge, ip, 0).a;
        if (ek < 0.95 || abs(ek - 0.96) < 0.01) { discard; }
        let e = textureLoad(t_gn, ip, 0).b * 510.0;
        let occ = smoothstep(v.prm.x + 3.0, v.prm.x + 10.0, v.world.y + e) * smoothstep(4.0, 9.0, e);
        if (occ < 0.05) { discard; }
        // Rand heller als die Fläche (Lesbarkeit), sanft pulsierend
        let ts = 1.0 / vec2<f32>(textureDimensions(t_acol).xy);
        let l = i32(v.ext.x);
        let nb = textureSampleLevel(t_acol, s_near, v.uv + vec2<f32>(ts.x, 0.0), l, 0.0).a
            * textureSampleLevel(t_acol, s_near, v.uv - vec2<f32>(ts.x, 0.0), l, 0.0).a
            * textureSampleLevel(t_acol, s_near, v.uv + vec2<f32>(0.0, ts.y), l, 0.0).a
            * textureSampleLevel(t_acol, s_near, v.uv - vec2<f32>(0.0, ts.y), l, 0.0).a;
        let rim = 1.0 - step(0.45, nb);
        let a = (0.22 + rim * 0.5) * occ * v.col.a * (0.85 + 0.15 * sin(G.screen.z * 3.0));
        return vec4<f32>(v.col.rgb * a, a);
    }
    let c = textureSampleLevel(t_acol, s_near, v.uv, i32(v.ext.x), 0.0);
    if (c.a < 0.45) { discard; }
    let a = v.col.a;
    var rgb = c.rgb * v.col.rgb;
    if ((v.ext.w & 4u) != 0u) { rgb *= 2.0; }
    return vec4<f32>(rgb * a, a);
}

// ---------------------------------------------------------------- UI (Bildschirm-Pixel)
@vertex
fn vs_ui(v: VIn) -> VOut {
    var o: VOut;
    let sc = G.screen.w;
    let p = v.pos * sc;
    o.clip = vec4<f32>(p.x / G.screen.x * 2.0 - 1.0, 1.0 - p.y / G.screen.y * 2.0, 0.0, 1.0);
    o.uv = v.uv;
    o.col = vec4<f32>(pow(v.col.rgb, vec3<f32>(2.2)), v.col.a);
    o.ext = v.ext;
    o.prm = v.prm;
    o.world = v.pos;
    return o;
}

@fragment
fn fs_ui(v: VOut) -> @location(0) vec4<f32> {
    let mode = v.ext.y;
    if (mode == 2u) {
        return vec4<f32>(v.col.rgb * v.col.a, v.col.a);
    }
    if (mode == 6u) {
        let d = length(v.uv * 2.0 - 1.0);
        let a = (1.0 - smoothstep(0.2, 1.0, d)) * v.col.a;
        return vec4<f32>(v.col.rgb * a, a);
    }
    if (mode == 8u) {
        // Zierschrift: eigene bilineare Mischung (WebGL erlaubt nur einen Sampler je Textur),
        // vormultipliziert gemischt, damit die Kanten nicht dunkel ausfransen
        let dim = vec2<f32>(textureDimensions(t_acol).xy);
        let px = v.uv * dim - 0.5;
        let fr = fract(px);
        let b = (floor(px) + 0.5) / dim;
        let d = 1.0 / dim;
        let l = i32(v.ext.x);
        let c00 = textureSampleLevel(t_acol, s_near, b, l, 0.0);
        let c10 = textureSampleLevel(t_acol, s_near, b + vec2<f32>(d.x, 0.0), l, 0.0);
        let c01 = textureSampleLevel(t_acol, s_near, b + vec2<f32>(0.0, d.y), l, 0.0);
        let c11 = textureSampleLevel(t_acol, s_near, b + d, l, 0.0);
        let p00 = vec4<f32>(c00.rgb * c00.a, c00.a);
        let p10 = vec4<f32>(c10.rgb * c10.a, c10.a);
        let p01 = vec4<f32>(c01.rgb * c01.a, c01.a);
        let p11 = vec4<f32>(c11.rgb * c11.a, c11.a);
        let m = mix(mix(p00, p10, fr.x), mix(p01, p11, fr.x), fr.y);
        if (m.a < 0.01) { discard; }
        return vec4<f32>(m.rgb * v.col.rgb * v.col.a, m.a * v.col.a);
    }
    if (mode == 7u) {
        // Seekarte: Papierbild, leicht weich gefiltert
        let m = textureSampleLevel(t_map, s_lin, v.uv, 0.0);
        return vec4<f32>(m.rgb * v.col.rgb * v.col.a, v.col.a);
    }
    let c = textureSampleLevel(t_acol, s_near, v.uv, i32(v.ext.x), 0.0);
    if (c.a < 0.45) { discard; }
    var rgb = c.rgb * v.col.rgb;
    if ((v.ext.w & 16u) != 0u) {
        // Graustufen (gesperrt)
        rgb = vec3<f32>(luma(rgb) * 0.6);
    }
    return vec4<f32>(rgb * v.col.a, v.col.a);
}

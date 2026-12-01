// Gemeinsame Daten aller Durchgänge.
struct Light {
    pos: vec4<f32>,   // x, y (Bodenposition), z (Höhe), Radius
    col: vec4<f32>,   // rgb (HDR), Flackern
};
struct Globals {
    view: vec4<f32>,      // Ursprung xy (Welt-px oben links), Größe zw (Low-Res)
    screen: vec4<f32>,    // Bildschirm b, h, Zeit, Skalierung
    ambient: vec4<f32>,   // Umgebungslicht rgb, Himmelsanteil
    sun_dir: vec4<f32>,   // Richtung xyz (zum Licht), Schattenstärke
    sun_col: vec4<f32>,   // rgb, Glanzstärke
    fog: vec4<f32>,       // Nebelfarbe, Dichte
    lift: vec4<f32>,      // Farbkorrektur Schatten rgb, Kontrast
    gain: vec4<f32>,      // Lichter rgb, Sättigung
    misc: vec4<f32>,      // Vignette, Körnung, Bloom, Belichtung
    water_a: vec4<f32>,   // flach rgb, Wellenstärke
    water_b: vec4<f32>,   // tief rgb, Klarheit
    water_c: vec4<f32>,   // Schaum/Glanz rgb, Schaumbreite
    map: vec4<f32>,       // Kartengröße px, Maskentexelgröße px, Abgrund-Tiefe
    counts: vec4<f32>,    // Lichteranzahl, Blitz (Gewitter), Weiß-Blende, Rot-Blende
    hd: vec4<f32>,        // HD-2D: Kippung, Tiefenschärfe, Fokuszeile, Lichtstrahlen
    hd2: vec4<f32>,       // HD-2D: Verdeckung, Bokeh-Staub, Randlicht, Farbsaum
    hd3: vec4<f32>,       // FullHD: weiche Normalen, Auflösungsstufe, Comic/Tusche (Startgebiet), frei
    fx0: vec4<f32>,       // Aufprallbild, wenig Leben, Tinten-Übergang, Kinobalken
    fx1: vec4<f32>,       // Druckwelle: Weltort xy, Radius, Stärke
    fx2: vec4<f32>,       // Wetter: Nässe, Schnee, Asche, Windstärke
    fx3: vec4<f32>,       // Hitzeflimmern, Nacht, Zoom, Sterne
    fx4: vec4<f32>,       // Rückstrahlung, leuchtende Flächen, Randlicht der Lichter, Lesbarkeit
    fx5: vec4<f32>,       // Spieler xy (Pflanzen biegen sich weg), Windrichtung xy
    fx6: vec4<f32>,       // Wolkenbedeckung, Titelbild, Titelzeit, frei
    fx7: vec4<f32>,       // Gezeiten am Ende der Welt: Rechteck x0, y0, x1, y1 (px)
    fx8: vec4<f32>,       // Gezeiten: Wasserkante (0 Nordwest … 1 Südost), an, frei, frei
    tone_lo: vec4<f32>,   // Farbtrennung: Faktor Schatten
    tone_hi: vec4<f32>,   // Farbtrennung: Faktor Lichter
    sea_dark: vec4<f32>,  // Startgebiet: Meer dunkelt nach Osten ab (x Beginn, x Ende, Stärke, Himmelsblau)
    lights: array<Light, 48>,
};
@group(0) @binding(0) var<uniform> G: Globals;
@group(0) @binding(1) var s_near: sampler;
@group(0) @binding(2) var s_lin: sampler;

fn hash21(p: vec2<f32>) -> f32 {
    let h = dot(p, vec2<f32>(127.1, 311.7));
    return fract(sin(h) * 43758.5453);
}
fn luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.299, 0.587, 0.114));
}

// Schrägsicht (HD-2D-Diorama): Bildschirm (0..1) → Low-Res-Bild (0..1).
// Oben liegt die Welt ferner (gestaucht), unten näher (vergrößert). Gegenstück: Frame::screen_to_src.
fn tilt_src(uv: vec2<f32>) -> vec2<f32> {
    let c = G.hd.x;
    let d = 1.0 + c * uv.y;
    return vec2<f32>(0.5 + (uv.x - 0.5) / d, uv.y * (1.0 + c) / d);
}

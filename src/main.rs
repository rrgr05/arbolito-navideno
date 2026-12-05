// Oculta la consola en compilación release (Windows)
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{
    self, pos2, vec2, Align2, Color32, FontId, Mesh, Pos2, Rect, Shape, Stroke, Vec2, ViewportCommand,
    ViewportId, WindowLevel,
};
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;
use std::time::Duration;

// ---------- Opciones ----------

#[derive(PartialEq, Clone, Copy, Serialize, Deserialize)]
enum EstiloArbol {
    Real,
    Actual,
    Caricatura,
}

#[derive(PartialEq, Clone, Copy, Serialize, Deserialize)]
enum EstiloGuirnalda {
    Espumillon,
    Perlas,
    Cinta,
}

#[derive(PartialEq, Clone, Copy, Serialize, Deserialize)]
enum OrientacionGuirnalda {
    EspiralDerecha,
    EspiralIzquierda,
    Horizontal,
}

#[derive(PartialEq, Clone, Copy, Serialize, Deserialize)]
enum ColorGuirnalda {
    Dorada,
    Plateada,
    Roja,
    Verde,
    Azul,
    Multicolor,
}

impl ColorGuirnalda {
    fn nombre(self) -> &'static str {
        match self {
            Self::Dorada => "Dorada",
            Self::Plateada => "Plateada",
            Self::Roja => "Roja",
            Self::Verde => "Verde",
            Self::Azul => "Azul",
            Self::Multicolor => "Multicolor",
        }
    }
}

#[derive(PartialEq, Clone, Copy, Serialize, Deserialize)]
enum ColorArbol {
    Verde,
    Blanco,
    Negro,
    /// Color elegido por el usuario (App::color_propio)
    Personalizado,
}

/// Tonos (muy oscuro, oscuro, base, claro) sacados de un color personalizado.
fn tonos(c: Color32) -> (Color32, Color32, Color32, Color32) {
    (escalar(c, 0.12), escalar(c, 0.45), c, mezclar(c, Color32::WHITE, 0.35))
}

#[derive(PartialEq, Clone, Copy, Serialize, Deserialize)]
enum ColorAdornos {
    Multicolor,
    Rojo,
    Dorado,
    Plateado,
    Azul,
}

#[derive(PartialEq, Clone, Copy, Serialize, Deserialize)]
enum ModoLuces {
    Apagadas,
    Fijas,
    Parpadeo,
    Secuencia,
    Respirar,
    Pulso,
    Destellos,
    Cascada,
    CicloColor,
    Espectro,
    OndaArcoiris,
    Aurora,
    Degradado,
    Transicion,
}

const MODOS: [ModoLuces; 14] = [
    ModoLuces::Apagadas,
    ModoLuces::Fijas,
    ModoLuces::Parpadeo,
    ModoLuces::Secuencia,
    ModoLuces::Respirar,
    ModoLuces::Pulso,
    ModoLuces::Destellos,
    ModoLuces::Cascada,
    ModoLuces::CicloColor,
    ModoLuces::Espectro,
    ModoLuces::OndaArcoiris,
    ModoLuces::Aurora,
    ModoLuces::Degradado,
    ModoLuces::Transicion,
];

#[derive(PartialEq, Clone, Copy, Serialize, Deserialize)]
enum ColorLuces {
    Multicolor,
    Calidas,
    Blancas,
    Azules,
    Arcoiris,
}

impl ColorAdornos {
    fn nombre(self) -> &'static str {
        match self {
            Self::Multicolor => "Multicolor",
            Self::Rojo => "Rojo",
            Self::Dorado => "Dorado",
            Self::Plateado => "Plateado",
            Self::Azul => "Azul",
        }
    }
}

impl ModoLuces {
    fn nombre(self) -> &'static str {
        match self {
            Self::Apagadas => "Apagadas",
            Self::Fijas => "Fijas",
            Self::Parpadeo => "Parpadeo",
            Self::Secuencia => "Secuencia",
            Self::Respirar => "Respirar (suave)",
            Self::Pulso => "Pulso",
            Self::Destellos => "Destellos",
            Self::Cascada => "Cascada",
            Self::CicloColor => "Ciclo de color",
            Self::Espectro => "Espectro",
            Self::OndaArcoiris => "Onda arcoíris",
            Self::Aurora => "Aurora",
            Self::Degradado => "Degradado",
            Self::Transicion => "Transición (morph)",
        }
    }

    /// Efectos que ponen su propio color (ignoran "Color luces").
    fn color_propio(self) -> bool {
        matches!(
            self,
            Self::CicloColor | Self::Espectro | Self::OndaArcoiris | Self::Aurora | Self::Degradado | Self::Transicion
        )
    }
}

fn hsv(h: f32, s: f32, v: f32) -> Color32 {
    egui::ecolor::Hsva::new(h.rem_euclid(1.0), s, v, 1.0).into()
}

impl ColorLuces {
    fn nombre(self) -> &'static str {
        match self {
            Self::Multicolor => "Multicolor",
            Self::Calidas => "Cálidas",
            Self::Blancas => "Blancas",
            Self::Azules => "Azules",
            Self::Arcoiris => "Arcoíris",
        }
    }
}

// ---------- Utilidades ----------

/// Generador pseudoaleatorio simple (xorshift) para resultados reproducibles.
struct Rng(u64);
impl Rng {
    fn new(s: u64) -> Self {
        Rng(s.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// Estado del modo captura (imágenes para el README).
struct Captura {
    dir: std::path::PathBuf,
    paso: usize,
    listo_en: f64,
    pedida: bool,
    desplazar: f32,
    /// escena de opciones: el panel se muestra en la ventana principal
    panel: bool,
}

/// Franja de nieve posada sobre una rama (coordenadas normalizadas del lienzo).
struct FranjaNieve {
    x: f32,
    y: f32,
    dir: Vec2,
    largo: f32,
    grosor: f32,
    umbral: f32,
    /// rama de atrás asomando por un lado: algo más apagada
    fondo: bool,
}

/// Coordenadas normalizadas (0..1) -> píxeles, en un cuadrado centrado.
struct Lienzo {
    origen: Pos2,
    lado: f32,
}
impl Lienzo {
    fn new(rect: Rect) -> Self {
        // Margen arriba para que el brillo de la estrella no se corte
        let lado = (rect.width() / 0.85).min(rect.height() / 1.06);
        Self {
            origen: pos2(rect.center().x - lado / 2.0, rect.top() + lado * 0.06),
            lado,
        }
    }
    fn p(&self, x: f32, y: f32) -> Pos2 {
        pos2(self.origen.x + x * self.lado, self.origen.y + y * self.lado)
    }
    fn s(&self, v: f32) -> f32 {
        v * self.lado
    }
}

fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

fn mezclar(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

fn escalar(c: Color32, k: f32) -> Color32 {
    mezclar(Color32::BLACK, c, k)
}

fn con_alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0) as u8)
}

fn elipse(c: Pos2, rx: f32, ry: f32) -> Vec<Pos2> {
    (0..40)
        .map(|k| {
            let a = k as f32 / 40.0 * 2.0 * PI;
            c + vec2(a.cos() * rx, a.sin() * ry)
        })
        .collect()
}

/// Posición del cursor en la pantalla (píxeles físicos), vía Win32.
#[cfg(windows)]
fn cursor_global() -> Option<Pos2> {
    #[repr(C)]
    struct Punto {
        x: i32,
        y: i32,
    }
    #[link(name = "user32")]
    extern "system" {
        fn GetCursorPos(p: *mut Punto) -> i32;
    }
    let mut p = Punto { x: 0, y: 0 };
    // SAFETY: GetCursorPos solo escribe en la estructura que le pasamos.
    (unsafe { GetCursorPos(&mut p) } != 0).then(|| pos2(p.x as f32, p.y as f32))
}

#[cfg(not(windows))]
fn cursor_global() -> Option<Pos2> {
    None
}

/// Nombre del mutex de instancia única (el instalador también lo usa).
const MUTEX_APP: &str = "ArbolitoNavidenoInstanciaUnica";

#[cfg(windows)]
mod sistema {
    use std::ffi::c_void;

    #[repr(C)]
    struct EstadoEnergia {
        version: u32,
        control_mask: u32,
        state_mask: u32,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateMutexW(attr: *mut c_void, propio: i32, nombre: *const u16) -> *mut c_void;
        fn GetLastError() -> u32;
        fn GetCurrentProcess() -> *mut c_void;
        fn SetPriorityClass(proceso: *mut c_void, clase: u32) -> i32;
        fn SetProcessInformation(proceso: *mut c_void, clase: i32, info: *const c_void, tam: u32) -> i32;
        fn K32EmptyWorkingSet(proceso: *mut c_void) -> i32;
    }

    /// Devuelve a Windows la memoria que el proceso ya no está usando
    /// (lo que se ve en "Memoria" del Administrador de tareas).
    pub fn recortar_memoria() {
        // SAFETY: solo afecta al propio proceso; si falla no pasa nada.
        unsafe {
            K32EmptyWorkingSet(GetCurrentProcess());
        }
    }

    /// Devuelve false si ya hay otro arbolito abierto.
    pub fn instancia_unica(nombre: &str) -> bool {
        const ERROR_ALREADY_EXISTS: u32 = 183;
        let ancho: Vec<u16> = nombre.encode_utf16().chain(Some(0)).collect();
        // SAFETY: llamadas Win32 con un nombre terminado en 0; el mutex vive
        // hasta que el proceso termina (no se cierra a propósito).
        unsafe {
            let h = CreateMutexW(std::ptr::null_mut(), 0, ancho.as_ptr());
            !(h.is_null() || GetLastError() == ERROR_ALREADY_EXISTS)
        }
    }

    /// Prioridad baja + "modo eficiencia" (EcoQoS) de Windows 10/11.
    pub fn modo_eficiencia() {
        const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x4000;
        const PROCESS_POWER_THROTTLING: i32 = 4;
        const EXECUTION_SPEED: u32 = 0x1;
        const IGNORE_TIMER_RESOLUTION: u32 = 0x4;
        let estado = EstadoEnergia {
            version: 1,
            control_mask: EXECUTION_SPEED | IGNORE_TIMER_RESOLUTION,
            state_mask: EXECUTION_SPEED | IGNORE_TIMER_RESOLUTION,
        };
        // SAFETY: estructura con el formato de PROCESS_POWER_THROTTLING_STATE;
        // si la versión de Windows no lo admite, la llamada simplemente falla.
        unsafe {
            let p = GetCurrentProcess();
            SetPriorityClass(p, BELOW_NORMAL_PRIORITY_CLASS);
            SetProcessInformation(
                p,
                PROCESS_POWER_THROTTLING,
                &estado as *const EstadoEnergia as *const c_void,
                std::mem::size_of::<EstadoEnergia>() as u32,
            );
        }
    }
}

#[cfg(not(windows))]
mod sistema {
    pub fn instancia_unica(_: &str) -> bool {
        true
    }
    pub fn modo_eficiencia() {}
    pub fn recortar_memoria() {}
}

// ---------- Tema moderno y controles ----------

const ACENTO: Color32 = Color32::from_rgb(46, 165, 95);
const ROJO: Color32 = Color32::from_rgb(205, 55, 65);
const GRIS: Color32 = Color32::from_rgb(150, 156, 168);
const TARJETA: Color32 = Color32::from_rgb(33, 36, 44);
const FONDO: Color32 = Color32::from_rgb(21, 23, 29);

fn aplicar_estilo(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::dark();
    let v = &mut style.visuals;
    v.panel_fill = FONDO;
    v.window_fill = rgb(30, 33, 41);
    v.window_rounding = 12.0.into();
    v.menu_rounding = 10.0.into();
    v.window_stroke = Stroke::new(1.0_f32, rgb(55, 60, 72));
    v.extreme_bg_color = rgb(24, 26, 33);
    v.selection.bg_fill = ACENTO;
    v.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.slider_trailing_fill = true;
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.rounding = 8.0.into();
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, rgb(48, 52, 62));
    v.widgets.inactive.bg_fill = rgb(46, 50, 60);
    v.widgets.inactive.weak_bg_fill = rgb(46, 50, 60);
    v.widgets.inactive.bg_stroke = Stroke::NONE;
    v.widgets.hovered.bg_fill = rgb(60, 66, 80);
    v.widgets.hovered.weak_bg_fill = rgb(60, 66, 80);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACENTO);
    v.widgets.active.bg_fill = ACENTO;
    v.widgets.active.weak_bg_fill = ACENTO;
    v.widgets.open.weak_bg_fill = rgb(60, 66, 80);

    let s = &mut style.spacing;
    s.item_spacing = vec2(8.0, 8.0);
    s.button_padding = vec2(12.0, 6.0);
    s.interact_size.y = 26.0;
    s.slider_width = 200.0;
    s.menu_margin = egui::Margin::same(8.0);

    use egui::TextStyle;
    style.text_styles.insert(TextStyle::Body, FontId::proportional(14.5));
    style.text_styles.insert(TextStyle::Button, FontId::proportional(14.5));
    style.text_styles.insert(TextStyle::Small, FontId::proportional(12.0));
    ctx.set_style(style);
}

fn sub(t: &str) -> egui::RichText {
    egui::RichText::new(t).size(12.0).color(GRIS)
}

/// Sección con fondo redondeado.
/// Versión (tomada de Cargo.toml) y autor del programa.
fn acerca_de(ui: &mut egui::Ui) {
    ui.label(egui::RichText::new("Arbolito navideño").strong().size(16.0));
    ui.label(format!("Versión {}", env!("CARGO_PKG_VERSION")));
    ui.label("Hecho por Randy Garcia");
    ui.hyperlink_to("Página del proyecto en GitHub", "https://github.com/rrgr05/arbolito-navideno");
    ui.label(egui::RichText::new("Licencia MIT").weak());
}

fn tarjeta(ui: &mut egui::Ui, icono: &str, titulo: &str, contenido: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::none()
        .fill(TARJETA)
        .rounding(12.0)
        .stroke(Stroke::new(1.0_f32, rgb(46, 50, 60)))
        .inner_margin(egui::Margin::same(12.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new(format!("{icono}  {titulo}")).size(15.5).strong().color(Color32::WHITE));
            ui.add_space(2.0);
            contenido(ui);
        });
    ui.add_space(10.0);
}

/// Interruptor tipo iOS/Windows 11.
fn toggle(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let tam = vec2(40.0, 22.0);
    let (rect, mut resp) = ui.allocate_exact_size(tam, egui::Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let k = ui.ctx().animate_bool(resp.id, *on);
        let r = rect.height() / 2.0;
        let mut fondo = mezclar(rgb(72, 77, 90), ACENTO, k);
        if resp.hovered() {
            fondo = mezclar(fondo, Color32::WHITE, 0.08);
        }
        ui.painter().rect_filled(rect, r, fondo);
        let x = egui::lerp((rect.left() + r)..=(rect.right() - r), k);
        ui.painter().circle_filled(pos2(x, rect.center().y), r * 0.75, Color32::WHITE);
    }
    resp
}

fn fila_toggle(ui: &mut egui::Ui, texto: &str, on: &mut bool) {
    ui.horizontal(|ui| {
        ui.label(texto);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            toggle(ui, on);
        });
    });
}

/// Botones segmentados (como las pestañas de Windows 11).
fn segmentado<T: PartialEq + Copy>(ui: &mut egui::Ui, valor: &mut T, opciones: &[(T, &str)]) {
    egui::Frame::none()
        .fill(rgb(22, 24, 30))
        .rounding(10.0)
        .inner_margin(egui::Margin::same(3.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let n = opciones.len() as f32;
            let ancho = (ui.available_width() - (n - 1.0) * 4.0) / n;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for &(v, txt) in opciones {
                    let sel = *valor == v;
                    let boton = egui::Button::new(egui::RichText::new(txt).color(if sel { Color32::WHITE } else { GRIS }))
                        .fill(if sel { ACENTO } else { Color32::TRANSPARENT })
                        .stroke(Stroke::NONE)
                        .rounding(8.0)
                        .min_size(vec2(ancho, 28.0));
                    if ui.add(boton).clicked() {
                        *valor = v;
                    }
                }
            });
        });
}

// ---------- Geometría del árbol ----------

const CIMA: f32 = 0.075;
const BASE: f32 = 0.80;
const PISOS: f32 = 8.0;

/// Contorno suave del cono (esbelto, tipo abeto real).
fn envolvente(y: f32) -> f32 {
    let s = ((y - CIMA) / (BASE - CIMA)).clamp(0.0, 1.0);
    0.31 * s.powf(0.9) + 0.012
}

/// Posición dentro del piso actual (0 = arriba del piso, 1 = abajo).
fn frac_piso(y: f32) -> f32 {
    (((y - CIMA) / (BASE - CIMA)).clamp(0.0, 0.9999) * PISOS).fract()
}

/// Medio ancho real con forma de pisos (abeto escalonado).
fn medio_ancho(y: f32) -> f32 {
    if !(CIMA..=BASE).contains(&y) {
        return 0.0;
    }
    envolvente(y) * (0.72 + 0.28 * frac_piso(y))
}

fn punto_en_arbol(rng: &mut Rng) -> (f32, f32) {
    loop {
        let y = CIMA + 0.06 + rng.f() * (BASE - CIMA - 0.09);
        let hw = medio_ancho(y);
        if hw > 0.04 {
            let x = 0.5 + (rng.f() * 2.0 - 1.0) * hw * 0.78;
            return (x, y);
        }
    }
}

/// Punto sobre una espiral que rodea el árbol: (x, y, profundidad z en -1..1)
fn espiral(s: f32, vueltas: f32, fase: f32) -> (f32, f32, f32) {
    let y = CIMA + 0.03 + s * (BASE - CIMA - 0.05);
    let th = s * vueltas * 2.0 * PI + fase;
    let hw = medio_ancho(y).min(envolvente(y) * 0.82);
    (0.5 + hw * th.sin(), y, th.cos())
}

const PALETA: [(u8, u8, u8); 6] = [
    (215, 25, 40),
    (250, 195, 35),
    (35, 100, 225),
    (190, 40, 190),
    (255, 125, 15),
    (25, 195, 205),
];

/// Genera las agujas del árbol (se cachea porque son miles de trazos).
fn generar_arbol(
    l: &Lienzo,
    estilo: EstiloArbol,
    color: ColorArbol,
    propio: Color32,
    nieve: bool,
    rect: Rect,
    ctx: &egui::Context,
) -> (Vec<Shape>, Option<egui::TextureHandle>) {
    match estilo {
        EstiloArbol::Real => generar_real(l, color, propio, nieve, rect, ctx.pixels_per_point(), ctx),
        EstiloArbol::Actual => generar_agujas(l, color, propio, nieve, rect, ctx.pixels_per_point(), ctx),
        EstiloArbol::Caricatura => (generar_caricatura(l, color, propio, nieve), None),
    }
}

/// Degradado de 3 colores.
fn grad3(a: Color32, b: Color32, c: Color32, k: f32) -> Color32 {
    let k = k.clamp(0.0, 1.0);
    if k < 0.5 {
        mezclar(a, b, k * 2.0)
    } else {
        mezclar(b, c, k * 2.0 - 1.0)
    }
}

type Trazo = (f32, Pos2, Pos2, f32, Color32);

/// Árbol realista: se generan ~100.000 agujas sobre ramas en 3D y se pintan
/// UNA vez con antialiasing (tiny-skia) en una textura. Cada fotograma solo
/// dibuja esa imagen, así que es denso y ligero a la vez.
fn generar_real(l: &Lienzo, color: ColorArbol, propio: Color32, nieve: bool, rect: Rect, ppp: f32, ctx: &egui::Context) -> (Vec<Shape>, Option<egui::TextureHandle>) {
    use tiny_skia as sk;
    let (oscuro, medio, claro, brote) = match color {
        ColorArbol::Verde => (rgb(4, 22, 12), rgb(28, 74, 40), rgb(80, 132, 70), rgb(150, 188, 100)),
        ColorArbol::Blanco => (rgb(92, 102, 126), rgb(198, 206, 222), rgb(240, 244, 250), rgb(255, 255, 255)),
        ColorArbol::Negro => (rgb(2, 2, 3), rgb(24, 25, 29), rgb(62, 64, 72), rgb(108, 110, 120)),
        ColorArbol::Personalizado => tonos(propio),
    };
    let madera = match color {
        ColorArbol::Verde => rgb(45, 32, 20),
        ColorArbol::Blanco => rgb(160, 165, 180),
        ColorArbol::Negro => rgb(18, 16, 16),
        ColorArbol::Personalizado => rgb(45, 32, 20),
    };

    let w = (rect.width() * ppp).ceil().max(1.0) as u32;
    let h = (rect.height() * ppp).ceil().max(1.0) as u32;
    let Some(mut pm) = sk::Pixmap::new(w, h) else {
        return (Vec::new(), None);
    };
    let px = |p: Pos2| ((p.x - rect.min.x) * ppp, (p.y - rect.min.y) * ppp);

    // Interior en sombra: núcleo opaco con bordes difuminados
    let sombra = mezclar(oscuro, Color32::BLACK, 0.2);
    let bandas = 40;
    for k in 0..bandas {
        let y0 = CIMA + 0.02 + k as f32 / bandas as f32 * (BASE - CIMA - 0.03);
        let y1 = CIMA + 0.02 + (k + 1) as f32 / bandas as f32 * (BASE - CIMA - 0.03);
        let e = envolvente(y1) * 0.9;
        let (xl, ya) = px(l.p(0.5 - e, y0));
        let (xr, yb) = px(l.p(0.5 + e, y1 + 0.004));
        let c = |a: u8| sk::Color::from_rgba8(sombra.r(), sombra.g(), sombra.b(), a);
        let Some(shader) = sk::LinearGradient::new(
            sk::Point::from_xy(xl, ya),
            sk::Point::from_xy(xr, ya),
            vec![
                sk::GradientStop::new(0.0, c(0)),
                sk::GradientStop::new(0.22, c(255)),
                sk::GradientStop::new(0.78, c(255)),
                sk::GradientStop::new(1.0, c(0)),
            ],
            sk::SpreadMode::Pad,
            sk::Transform::identity(),
        ) else {
            continue;
        };
        let paint = sk::Paint { shader, ..Default::default() };

        if let Some(r) = sk::Rect::from_ltrb(xl, ya, xr, yb) {
            pm.fill_rect(r, &paint, sk::Transform::identity(), None);
        }
    }

    let mut trazos: Vec<Trazo> = Vec::with_capacity(140_000);
    let mut rng = Rng::new(9191);
    let fino = l.s(0.0021).max(0.7);

    let agujas = |trazos: &mut Vec<Trazo>, rng: &mut Rng, p: Pos2, dir: Vec2, z: f32, luz: f32, t: f32, s: f32, n: usize| {
        for _ in 0..n {
            let ang = (rng.f() * 2.0 - 1.0) * 1.35;
            let (sa, ca) = ang.sin_cos();
            let d = (vec2(dir.x * ca - dir.y * sa, dir.x * sa + dir.y * ca) + vec2(0.0, 0.4)).normalized();
            let largo = l.s(0.0035 + 0.0055 * rng.f()) * (0.7 + 0.5 * s);
            let mut col = grad3(oscuro, medio, claro, luz + 0.22 * (rng.f() - 0.5));
            if t > 0.78 && rng.f() < 0.6 {
                col = mezclar(col, brote, (t - 0.78) * 2.2);
            }
            trazos.push((z + 0.0001 * rng.f(), p, p + d * largo, fino, col));
        }
        if nieve && color != ColorArbol::Blanco && z > 0.0 && t > 0.3 && rng.f() < 0.45 {
            let pa = p - vec2(0.0, fino);
            trazos.push((z + 0.01, pa, pa + dir * l.s(0.009), fino * 2.4, rgb(245, 248, 252)));
        }
    };

    let ramas = 620;
    for r in 0..ramas {
        let s = (r as f32 + rng.f()) / ramas as f32;
        let y = CIMA + 0.004 + s.powf(1.15) * (BASE - CIMA - 0.004);
        let phi = rng.f() * 2.0 * PI;
        let largo = envolvente(y) * (0.7 + 0.3 * rng.f());
        let caida = 0.12 + 0.22 * rng.f();
        let (sx, cz) = (phi.sin(), phi.cos());
        let puntos = 16;
        let mut previo = l.p(0.5, y);
        for j in 1..=puntos {
            let t = j as f32 / puntos as f32;
            let x = 0.5 + t * largo * sx;
            let yy = y + t * largo * caida - t * t * largo * 0.12 + 0.003 * (t * 9.0 + phi * 3.0).sin();
            let z = t * cz;
            let p = l.p(x, yy);
            let dir = (p - previo).normalized();
            let luz = (0.14 + 0.5 * (z * 0.5 + 0.5) + 0.18 * (-sx * 0.5 + 0.5)) * (0.3 + 0.7 * t);
            if t < 0.5 {
                trazos.push((z - 0.02, previo, p, fino * 1.6, madera));
            }
            agujas(&mut trazos, &mut rng, p, dir, z, luz, t, s, 6);

            if t > 0.2 && t < 0.9 && rng.f() < 0.38 {
                let lado = if rng.f() < 0.5 { -1.0 } else { 1.0 };
                let ang = lado * (0.45 + 0.45 * rng.f());
                let (sa, ca) = ang.sin_cos();
                let dt = (vec2(dir.x * ca - dir.y * sa, dir.x * sa + dir.y * ca) + vec2(0.0, 0.25)).normalized();
                let lt = l.s(largo * (0.18 + 0.12 * rng.f()));
                let mut q0 = p;
                for k in 1..=6 {
                    let q = p + dt * lt * (k as f32 / 6.0);
                    if k <= 2 {
                        trazos.push((z - 0.01, q0, q, fino, madera));
                    }
                    agujas(&mut trazos, &mut rng, q, dt, z + 0.005, luz * 1.05, t + 0.12 * k as f32 / 6.0, s, 4);
                    q0 = q;
                }
            }
            previo = p;
        }
    }

    // Guía (punta) vertical
    for k in 0..14 {
        let t = k as f32 / 14.0;
        let p = l.p(0.5, CIMA - 0.015 + t * 0.07);
        agujas(&mut trazos, &mut rng, p, vec2(0.0, -1.0), 0.5, 0.75, 0.9, 0.1, 6);
    }

    trazos.sort_by(|a, b| a.0.total_cmp(&b.0));

    let mut paint = sk::Paint { anti_alias: true, ..Default::default() };

    let mut trazo = sk::Stroke { line_cap: sk::LineCap::Round, ..Default::default() };

    for &(_, a, b, wd, col) in &trazos {
        let [r, g, bl, al] = col.to_srgba_unmultiplied();
        paint.set_color_rgba8(r, g, bl, al);
        trazo.width = wd * ppp;
        let (ax, ay) = px(a);
        let (bx, by) = px(b);
        let mut pb = sk::PathBuilder::new();
        pb.move_to(ax, ay);
        pb.line_to(bx, by);
        if let Some(path) = pb.finish() {
            pm.stroke_path(&path, &paint, &trazo, sk::Transform::identity(), None);
        }
    }

    let img = egui::ColorImage::from_rgba_premultiplied([w as usize, h as usize], pm.data());
    let tex = ctx.load_texture("arbol_real", img, egui::TextureOptions::LINEAR);
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    (vec![Shape::image(tex.id(), rect, uv, Color32::WHITE)], Some(tex))
}

/// Cuadrilátero con un color por vértice (degradado).
fn malla_quad(painter: &egui::Painter, p: [Pos2; 4], c: [Color32; 4]) {
    let mut m = Mesh::default();
    for i in 0..4 {
        m.colored_vertex(p[i], c[i]);
    }
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(m));
}

/// Elipse girada (polígono convexo).
fn elipse_rot(c: Pos2, rx: f32, ry: f32, ang: f32) -> Vec<Pos2> {
    let (s, co) = ang.sin_cos();
    (0..32)
        .map(|k| {
            let a = k as f32 / 32.0 * 2.0 * PI;
            let (x, y) = (a.cos() * rx, a.sin() * ry);
            c + vec2(x * co - y * s, x * s + y * co)
        })
        .collect()
}

/// Sombra suave elíptica (centro oscuro que se desvanece).
fn sombra_elipse(painter: &egui::Painter, c: Pos2, rx: f32, ry: f32, a: f32) {
    let mut m = Mesh::default();
    m.colored_vertex(c, con_alpha(Color32::BLACK, a));
    let n = 32u32;
    for k in 0..n {
        let ang = k as f32 / n as f32 * 2.0 * PI;
        m.colored_vertex(c + vec2(ang.cos() * rx, ang.sin() * ry), con_alpha(Color32::BLACK, 0.0));
    }
    for k in 0..n {
        m.add_triangle(0, 1 + k, 1 + (k + 1) % n);
    }
    painter.add(Shape::mesh(m));
}

/// Estrella dorada metálica con caras en relieve, iluminada desde arriba a la izquierda.
fn estrella_real(painter: &egui::Painter, c: Pos2, rext: f32, rint: f32, t: f32) {
    let punto = |k: i32, rad: f32| {
        let ang = -PI / 2.0 + k as f32 * PI / 5.0;
        c + vec2(ang.cos() * rad, ang.sin() * rad)
    };
    let (oscuro, oro, claro) = (rgb(110, 62, 4), rgb(222, 160, 30), rgb(255, 242, 175));
    let luz = -PI * 0.75;

    // soporte bajo la estrella
    let base = [c + vec2(-rint * 0.3, rint * 0.8), c + vec2(rint * 0.3, rint * 0.8), c + vec2(rint * 0.3, rint * 2.3), c + vec2(-rint * 0.3, rint * 2.3)];
    malla_quad(painter, base, [oro, escalar(oro, 0.6), escalar(oro, 0.4), escalar(oro, 0.7)]);

    // sombra
    for k in 0..10 {
        let (r1, r2) = if k % 2 == 0 { (rext, rint) } else { (rint, rext) };
        let s = vec2(rext * 0.06, rext * 0.1);
        painter.add(Shape::convex_polygon(vec![c + s, punto(k, r1) + s, punto(k + 1, r2) + s], con_alpha(Color32::BLACK, 0.3), Stroke::NONE));
    }

    // 5 puntas, cada una con 2 caras (una mira a la luz, otra no)
    for k in 0..5 {
        let punta = punto(2 * k, rext);
        for lado in [-1, 1] {
            let interior = punto(2 * k + lado, rint);
            let medio: Vec2 = (punta.to_vec2() + interior.to_vec2()) * 0.5 - c.to_vec2();
            let ang = medio.y.atan2(medio.x);
            let ilum = (0.5 + 0.5 * (ang - luz).cos()).clamp(0.0, 1.0);
            let cara = grad3(oscuro, oro, claro, 0.15 + 0.8 * ilum);
            let mut m = Mesh::default();
            m.colored_vertex(c, mezclar(cara, Color32::WHITE, 0.35));
            m.colored_vertex(punta, escalar(cara, 0.85));
            m.colored_vertex(interior, cara);
            m.add_triangle(0, 1, 2);
            painter.add(Shape::mesh(m));
        }
        // arista central con brillo
        painter.line_segment([c, punta], Stroke::new(1.0_f32, con_alpha(claro, 0.7)));
    }
    let contorno: Vec<Pos2> = (0..10).map(|k| punto(k, if k % 2 == 0 { rext } else { rint })).collect();
    painter.add(Shape::closed_line(contorno, Stroke::new(1.0_f32, rgb(140, 90, 10))));

    // destello animado
    let pd = c + vec2(-rext * 0.32, -rext * 0.28);
    let tam = rext * 0.45 * (0.6 + 0.4 * (t * 2.3).sin().abs());
    painter.line_segment([pd - vec2(tam, 0.0), pd + vec2(tam, 0.0)], Stroke::new(1.2_f32, con_alpha(Color32::WHITE, 0.85)));
    painter.line_segment([pd - vec2(0.0, tam), pd + vec2(0.0, tam)], Stroke::new(1.2_f32, con_alpha(Color32::WHITE, 0.85)));
    painter.circle_filled(pd, rext * 0.06, Color32::WHITE);
}

/// Regalo realista: papel estampado, caras con degradado, cinta satinada y lazo con bucles.
fn regalo_real(painter: &egui::Painter, caja: Rect, d: Vec2, col: Color32, cinta: Color32, idx: usize, cw: f32) {
    let (lt, rt, rb, lb) = (caja.left_top(), caja.right_top(), caja.right_bottom(), caja.left_bottom());
    sombra_elipse(painter, caja.center_bottom() + vec2(d.x * 0.6, -1.0), caja.width() * 0.75, caja.height() * 0.16, 0.55);

    // caras: frontal, superior y lateral
    malla_quad(painter, [lt, rt, rb, lb], [mezclar(col, Color32::WHITE, 0.12), col, escalar(col, 0.62), escalar(col, 0.72)]);
    malla_quad(
        painter,
        [lt, lt + d, rt + d, rt],
        [mezclar(col, Color32::WHITE, 0.32), mezclar(col, Color32::WHITE, 0.42), mezclar(col, Color32::WHITE, 0.25), mezclar(col, Color32::WHITE, 0.18)],
    );
    malla_quad(painter, [rt, rt + d, rb + d, rb], [escalar(col, 0.55), escalar(col, 0.45), escalar(col, 0.3), escalar(col, 0.42)]);

    // estampado del papel (recortado a la cara frontal)
    let p = painter.with_clip_rect(caja);
    let tinta = con_alpha(Color32::WHITE, 0.22);
    match idx % 3 {
        0 => {
            let paso = caja.width() / 6.0;
            for i in -8..14 {
                let x = caja.left() + i as f32 * paso;
                p.line_segment([pos2(x, caja.bottom()), pos2(x + caja.height(), caja.top())], Stroke::new(paso * 0.28, tinta));
            }
        }
        1 => {
            let paso = caja.width() / 7.0;
            for j in 0..12 {
                for i in 0..10 {
                    let x = caja.left() + (i as f32 + 0.5 * (j % 2) as f32) * paso;
                    let y = caja.top() + j as f32 * paso * 0.8;
                    p.circle_filled(pos2(x, y), paso * 0.17, tinta);
                }
            }
        }
        _ => {
            let paso = caja.width() / 5.0;
            for j in 0..8 {
                for i in 0..7 {
                    let q = pos2(caja.left() + (i as f32 + 0.5 * (j % 2) as f32) * paso, caja.top() + j as f32 * paso * 0.9);
                    let s = paso * 0.2;
                    for a in [0.0f32, PI / 3.0, 2.0 * PI / 3.0] {
                        let v = vec2(a.cos(), a.sin()) * s;
                        p.line_segment([q - v, q + v], Stroke::new(1.0_f32, tinta));
                    }
                }
            }
        }
    }

    // cinta satinada: bordes oscuros y brillo al centro
    let (o, m, cl) = (escalar(cinta, 0.65), cinta, mezclar(cinta, Color32::WHITE, 0.45));
    let cx = caja.center().x;
    let cy = caja.center().y;
    let h = cw * 0.5;
    malla_quad(painter, [pos2(cx - h, caja.top()), pos2(cx, caja.top()), pos2(cx, caja.bottom()), pos2(cx - h, caja.bottom())], [o, cl, escalar(cl, 0.8), escalar(o, 0.8)]);
    malla_quad(painter, [pos2(cx, caja.top()), pos2(cx + h, caja.top()), pos2(cx + h, caja.bottom()), pos2(cx, caja.bottom())], [cl, m, escalar(m, 0.75), escalar(cl, 0.8)]);
    malla_quad(painter, [pos2(caja.left(), cy - h), pos2(caja.right(), cy - h), pos2(caja.right(), cy), pos2(caja.left(), cy)], [o, escalar(o, 0.85), cl, cl]);
    malla_quad(painter, [pos2(caja.left(), cy), pos2(caja.right(), cy), pos2(caja.right(), cy + h), pos2(caja.left(), cy + h)], [cl, escalar(cl, 0.85), escalar(m, 0.7), m]);
    // cinta sobre la tapa y el lateral
    let t0 = pos2(cx, caja.top());
    malla_quad(painter, [t0 - vec2(h, 0.0), t0 - vec2(h, 0.0) + d, t0 + vec2(h, 0.0) + d, t0 + vec2(h, 0.0)], [cl, m, m, cl]);
    let tm = lt + d * 0.5;
    malla_quad(painter, [tm - vec2(0.0, h * 0.5), tm + vec2(caja.width(), -h * 0.5), tm + vec2(caja.width(), h * 0.5), tm + vec2(0.0, h * 0.5)], [m, cl, cl, m]);
    let sm = pos2(caja.right(), cy);
    malla_quad(painter, [sm - vec2(0.0, h), sm - vec2(0.0, h) + d, sm + vec2(0.0, h) + d, sm + vec2(0.0, h)], [escalar(m, 0.6), escalar(m, 0.5), escalar(m, 0.45), escalar(m, 0.55)]);

    // lazo: colas, bucles y nudo
    let k = t0 + d * 0.5;
    for lado in [-1.0f32, 1.0] {
        let fin = k + vec2(lado * cw * 1.6, cw * 1.5);
        malla_quad(painter, [k - vec2(cw * 0.2, 0.0), k + vec2(cw * 0.2, 0.0), fin + vec2(cw * 0.25, 0.0), fin - vec2(cw * 0.25, 0.0)], [m, m, o, o]);
    }
    for lado in [-1.0f32, 1.0] {
        let cb = k + vec2(lado * cw * 1.15, -cw * 0.55);
        let ang = lado * 0.4;
        painter.add(Shape::convex_polygon(elipse_rot(cb, cw * 1.25, cw * 0.75, ang), if lado < 0.0 { m } else { escalar(m, 0.85) }, Stroke::NONE));
        painter.add(Shape::convex_polygon(elipse_rot(cb + vec2(lado * cw * 0.1, cw * 0.05), cw * 0.7, cw * 0.32, ang), escalar(m, 0.45), Stroke::NONE));
        painter.add(Shape::convex_polygon(elipse_rot(cb + vec2(-lado * cw * 0.2, -cw * 0.42), cw * 0.6, cw * 0.14, ang), con_alpha(Color32::WHITE, 0.35), Stroke::NONE));
    }
    painter.circle_filled(k, cw * 0.5, escalar(m, 0.85));
    painter.circle_filled(k + vec2(-cw * 0.15, -cw * 0.15), cw * 0.2, con_alpha(Color32::WHITE, 0.5));
}

/// Pinta polígonos y trazos UNA vez (con antialiasing) en una textura.
fn rasterizar(
    rect: Rect,
    ppp: f32,
    ctx: &egui::Context,
    nombre: &str,
    rellenos: &[(Vec<Pos2>, Color32)],
    trazos: &[Trazo],
) -> (Vec<Shape>, Option<egui::TextureHandle>) {
    use tiny_skia as sk;
    let w = (rect.width() * ppp).ceil().max(1.0) as u32;
    let h = (rect.height() * ppp).ceil().max(1.0) as u32;
    let Some(mut pm) = sk::Pixmap::new(w, h) else {
        return (Vec::new(), None);
    };
    let px = |p: Pos2| ((p.x - rect.min.x) * ppp, (p.y - rect.min.y) * ppp);
    let mut paint = sk::Paint { anti_alias: true, ..Default::default() };


    for (poli, col) in rellenos {
        let [r, g, b, a] = col.to_srgba_unmultiplied();
        paint.set_color_rgba8(r, g, b, a);
        let mut pb = sk::PathBuilder::new();
        for (i, &p) in poli.iter().enumerate() {
            let (x, y) = px(p);
            if i == 0 {
                pb.move_to(x, y);
            } else {
                pb.line_to(x, y);
            }
        }
        pb.close();
        if let Some(path) = pb.finish() {
            pm.fill_path(&path, &paint, sk::FillRule::Winding, sk::Transform::identity(), None);
        }
    }

    let mut trazo = sk::Stroke { line_cap: sk::LineCap::Round, ..Default::default() };

    for &(_, a, b, wd, col) in trazos {
        let [r, g, bl, al] = col.to_srgba_unmultiplied();
        paint.set_color_rgba8(r, g, bl, al);
        trazo.width = wd * ppp;
        let (ax, ay) = px(a);
        let (bx, by) = px(b);
        let mut pb = sk::PathBuilder::new();
        pb.move_to(ax, ay);
        pb.line_to(bx, by);
        if let Some(path) = pb.finish() {
            pm.stroke_path(&path, &paint, &trazo, sk::Transform::identity(), None);
        }
    }

    let img = egui::ColorImage::from_rgba_premultiplied([w as usize, h as usize], pm.data());
    let tex = ctx.load_texture(nombre, img, egui::TextureOptions::LINEAR);
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    (vec![Shape::image(tex.id(), rect, uv, Color32::WHITE)], Some(tex))
}

/// Resplandor suave (degradado radial) para luces y estrella.
fn resplandor(painter: &egui::Painter, c: Pos2, r: f32, col: Color32, a: f32) {
    if a <= 0.004 {
        return;
    }
    let mut m = Mesh::default();
    m.colored_vertex(c, con_alpha(col, a));
    let n = 28u32;
    for k in 0..n {
        let ang = k as f32 / n as f32 * 2.0 * PI;
        m.colored_vertex(c + vec2(ang.cos(), ang.sin()) * r, con_alpha(col, 0.0));
    }
    for k in 0..n {
        m.add_triangle(0, 1 + k, 1 + (k + 1) % n);
    }
    painter.add(Shape::mesh(m));
}

/// Árbol de caricatura: pisos con bordes redondeados, colores planos y contorno grueso.
fn generar_caricatura(l: &Lienzo, color: ColorArbol, propio: Color32, nieve: bool) -> Vec<Shape> {
    let (base, claro, borde) = match color {
        ColorArbol::Verde => (rgb(55, 165, 75), rgb(120, 210, 110), rgb(18, 60, 28)),
        ColorArbol::Blanco => (rgb(238, 243, 250), rgb(255, 255, 255), rgb(105, 115, 140)),
        ColorArbol::Negro => (rgb(42, 42, 50), rgb(85, 85, 100), rgb(4, 4, 6)),
        ColorArbol::Personalizado => {
            let (muy_oscuro, _, base, claro) = tonos(propio);
            (base, claro, muy_oscuro)
        }
    };
    let pisos: [(f32, f32, f32); 4] = [(0.075, 0.30, 0.15), (0.19, 0.46, 0.21), (0.33, 0.63, 0.265), (0.48, 0.80, 0.31)];
    let grosor = l.s(0.007).max(2.0);
    let mut formas: Vec<Shape> = Vec::new();

    // Cada piso: triángulo + festones (círculos) en la base
    let piezas = |n: (f32, f32, f32)| -> (Vec<Pos2>, Vec<(Pos2, f32)>) {
        let tri = vec![l.p(0.5, n.0), l.p(0.5 + n.2, n.1), l.p(0.5 - n.2, n.1)];
        let k = 5;
        let r = n.2 / k as f32;
        let circ = (0..k)
            .map(|i| (l.p(0.5 - n.2 + r + i as f32 * 2.0 * r, n.1), l.s(r * 1.08)))
            .collect();
        (tri, circ)
    };
    for &n in pisos.iter().rev() {
        let (tri, circ) = piezas(n);
        // 1) contorno: todo dibujado con borde grueso
        formas.push(Shape::convex_polygon(tri.clone(), borde, Stroke::new(grosor * 2.0, borde)));
        for &(c, r) in &circ {
            formas.push(Shape::circle_filled(c, r + grosor, borde));
        }
        // 2) relleno encima (tapa los bordes interiores)
        formas.push(Shape::convex_polygon(tri.clone(), base, Stroke::NONE));
        for &(c, r) in &circ {
            formas.push(Shape::circle_filled(c, r, base));
        }
        // 3) brillo a la izquierda
        let a = l.p(0.5, n.0 + 0.03);
        let b = l.p(0.5 - n.2 * 0.55, n.1 - 0.02);
        formas.push(Shape::line_segment([a, b], Stroke::new(grosor * 1.4, claro)));
        // 4) nieve en la punta del piso
        if nieve && color != ColorArbol::Blanco {
            let alto = (n.1 - n.0) * 0.28;
            let ancho = n.2 * alto / (n.1 - n.0);
            formas.push(Shape::convex_polygon(
                vec![l.p(0.5, n.0), l.p(0.5 + ancho, n.0 + alto), l.p(0.5 - ancho, n.0 + alto)],
                Color32::WHITE,
                Stroke::NONE,
            ));
            for i in 0..3 {
                let x = 0.5 - ancho + ancho * (0.33 + 0.67 * i as f32);
                formas.push(Shape::circle_filled(l.p(x, n.0 + alto), l.s(ancho / 3.2), Color32::WHITE));
            }
        }
    }
    formas
}

fn generar_agujas(l: &Lienzo, color: ColorArbol, propio: Color32, nieve: bool, rect: Rect, ppp: f32, ctx: &egui::Context) -> (Vec<Shape>, Option<egui::TextureHandle>) {
    let (oscuro, claro, tinte) = match color {
        ColorArbol::Verde => (rgb(14, 52, 24), rgb(98, 170, 82), rgb(50, 105, 95)),
        ColorArbol::Blanco => (rgb(130, 140, 165), rgb(253, 254, 255), rgb(215, 228, 250)),
        ColorArbol::Negro => (rgb(6, 6, 8), rgb(92, 95, 105), rgb(35, 40, 58)),
        ColorArbol::Personalizado => {
            let (muy_oscuro, oscuro, base, _) = tonos(propio);
            (muy_oscuro, mezclar(base, Color32::WHITE, 0.2), oscuro)
        }
    };
    let mut rellenos: Vec<(Vec<Pos2>, Color32)> = Vec::new();

    // Relleno oscuro por piso para que no se vean huecos
    let relleno = mezclar(oscuro, claro, 0.08);
    for k in 0..PISOS as usize {
        let y0 = CIMA + (k as f32 / PISOS) * (BASE - CIMA);
        let y1 = CIMA + ((k + 1) as f32 / PISOS) * (BASE - CIMA);
        let a0 = medio_ancho(y0 + 0.001) * 0.92;
        let a1 = medio_ancho(y1 - 0.001) * 0.96;
        rellenos.push((
            vec![l.p(0.5 - a0, y0), l.p(0.5 + a0, y0), l.p(0.5 + a1, y1), l.p(0.5 - a1, y1)],
            relleno,
        ));
    }
    // Trazos de agujas ordenados por profundidad
    let mut rng = Rng::new(4242);
    let ancho = (l.s(0.0042)).max(1.0);
    let mut agujas: Vec<(f32, Pos2, Pos2, f32, Color32)> = Vec::with_capacity(10000);
    for _ in 0..8000 {
        let s = rng.f().sqrt();
        let y = CIMA + s * (BASE - CIMA);
        let hw = medio_ancho(y);
        let u = rng.f() * 2.0 - 1.0;
        let x = 0.5 + hw * u * 0.97;
        let z = rng.f();
        let f = frac_piso(y);

        // Dirección: hacia fuera y abajo; en el centro, más vertical
        let lado = if u >= 0.0 { 1.0 } else { -1.0 };
        let caida = 0.40 + 0.60 * rng.f() + (1.0 - u.abs()) * 0.5;
        let dir = vec2(lado * caida.cos(), caida.sin());
        let largo = (0.020 + 0.034 * rng.f()) * (0.55 + 0.6 * s);

        // Luz desde arriba a la izquierda + sombra bajo cada piso
        let luz = (0.12 + 0.58 * z + 0.22 * (1.0 - (u + 1.0) / 2.0)) * (0.5 + 0.5 * f)
            + 0.1 * (rng.f() - 0.5);
        let col = mezclar(mezclar(oscuro, claro, luz), tinte, rng.f() * 0.25);

        let p0 = l.p(x, y);
        let p1 = p0 + dir * l.s(largo);
        agujas.push((z, p0, p1, ancho, col));

        if nieve && color != ColorArbol::Blanco && z > 0.45 && rng.f() < 0.3 {
            let pm = p0 + dir * l.s(largo * 0.6) - vec2(0.0, ancho * 0.6);
            agujas.push((z + 0.001, p0 - vec2(0.0, ancho * 0.6), pm, ancho * 1.2, con_alpha(Color32::WHITE, 0.85)));
        }
    }
    agujas.sort_by(|a, b| a.0.total_cmp(&b.0));

    // Se pinta una sola vez en una textura: cada fotograma solo muestra la imagen
    rasterizar(rect, ppp, ctx, "arbol_actual", &rellenos, &agujas)
}

// ---------- Aplicación ----------

#[derive(PartialEq, Clone, Copy)]
struct ClaveCache {
    estilo: EstiloArbol,
    color: ColorArbol,
    propio: [u8; 3],
    nieve: bool,
    rect: [i32; 4],
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
#[derive(Clone, Copy)]
struct Decorado {
    estrella: bool,
    esferas: bool,
    cantidad_esferas: usize,
    color_adornos: ColorAdornos,
    monos: bool,
    bastones: bool,
    guirnalda: bool,
    estilo_guirnalda: EstiloGuirnalda,
    color_guirnalda: ColorGuirnalda,
    cantidad_guirnalda: usize,
    giro_guirnalda: f32,
    orientacion_guirnalda: OrientacionGuirnalda,
    regalos: bool,
    falda: bool,
    nieve_ramas: bool,
    nieve_cae: bool,
    nieve_acumula: bool,
    pinas: bool,
}

impl Default for Decorado {
    fn default() -> Self {
        Self::por_defecto(EstiloArbol::Actual)
    }
}

impl Decorado {
    /// Decorado inicial pensado para cada estilo.
    fn por_defecto(estilo: EstiloArbol) -> Self {
        let base = Self {
            estrella: true,
            esferas: true,
            cantidad_esferas: 22,
            color_adornos: ColorAdornos::Multicolor,
            monos: true,
            bastones: false,
            guirnalda: true,
            estilo_guirnalda: EstiloGuirnalda::Espumillon,
            color_guirnalda: ColorGuirnalda::Dorada,
            cantidad_guirnalda: 1,
            giro_guirnalda: 108.0,
            orientacion_guirnalda: OrientacionGuirnalda::EspiralDerecha,
            regalos: true,
            falda: true,
            nieve_ramas: false,
            nieve_cae: false,
            nieve_acumula: true,
            pinas: false,
        };
        match estilo {
            // Configuración elegida por el usuario como predeterminada
            EstiloArbol::Real => Self {
                monos: false,
                bastones: true,
                estilo_guirnalda: EstiloGuirnalda::Cinta,
                color_guirnalda: ColorGuirnalda::Azul,
                nieve_cae: true,
                ..base
            },
            EstiloArbol::Actual => base,
            EstiloArbol::Caricatura => Self {
                cantidad_esferas: 18,
                bastones: true,
                nieve_ramas: true,
                nieve_cae: true,
                ..base
            },
        }
    }

    fn de(a: &App) -> Self {
        Self {
            estrella: a.estrella,
            esferas: a.esferas,
            cantidad_esferas: a.cantidad_esferas,
            color_adornos: a.color_adornos,
            monos: a.monos,
            bastones: a.bastones,
            guirnalda: a.guirnalda,
            estilo_guirnalda: a.estilo_guirnalda,
            color_guirnalda: a.color_guirnalda,
            cantidad_guirnalda: a.cantidad_guirnalda,
            giro_guirnalda: a.giro_guirnalda,
            orientacion_guirnalda: a.orientacion_guirnalda,
            regalos: a.regalos,
            falda: a.falda,
            nieve_ramas: a.nieve_ramas,
            nieve_cae: a.nieve_cae,
            nieve_acumula: a.nieve_acumula,
            pinas: a.pinas,
        }
    }

    /// Limita valores que pudieran venir dañados del archivo de configuración.
    fn saneado(mut self) -> Self {
        self.cantidad_esferas = self.cantidad_esferas.min(50);
        self.cantidad_guirnalda = self.cantidad_guirnalda.clamp(1, 5);
        self.giro_guirnalda = if self.giro_guirnalda.is_finite() { self.giro_guirnalda.rem_euclid(360.0) } else { 108.0 };
        self
    }

    fn aplicar(self, a: &mut App) {
        a.estrella = self.estrella;
        a.esferas = self.esferas;
        a.cantidad_esferas = self.cantidad_esferas;
        a.color_adornos = self.color_adornos;
        a.monos = self.monos;
        a.bastones = self.bastones;
        a.guirnalda = self.guirnalda;
        a.estilo_guirnalda = self.estilo_guirnalda;
        a.color_guirnalda = self.color_guirnalda;
        a.cantidad_guirnalda = self.cantidad_guirnalda;
        a.giro_guirnalda = self.giro_guirnalda;
        a.orientacion_guirnalda = self.orientacion_guirnalda;
        a.regalos = self.regalos;
        a.falda = self.falda;
        a.nieve_ramas = self.nieve_ramas;
        a.nieve_cae = self.nieve_cae;
        a.nieve_acumula = self.nieve_acumula;
        a.pinas = self.pinas;
    }
}

fn indice(e: EstiloArbol) -> usize {
    match e {
        EstiloArbol::Real => 0,
        EstiloArbol::Actual => 1,
        EstiloArbol::Caricatura => 2,
    }
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct App {
    estilo: EstiloArbol,
    color_arbol: ColorArbol,
    /// Color del árbol cuando se elige "Propio"
    color_propio: [u8; 3],
    estrella: bool,
    esferas: bool,
    cantidad_esferas: usize,
    color_adornos: ColorAdornos,
    monos: bool,
    bastones: bool,
    guirnalda: bool,
    estilo_guirnalda: EstiloGuirnalda,
    color_guirnalda: ColorGuirnalda,
    cantidad_guirnalda: usize,
    giro_guirnalda: f32,
    orientacion_guirnalda: OrientacionGuirnalda,
    regalos: bool,
    falda: bool,
    nieve_ramas: bool,
    nieve_cae: bool,
    nieve_acumula: bool,
    pinas: bool,
    modo_luces: ModoLuces,
    color_luces: ColorLuces,
    velocidad: f32,
    cantidad_luces: usize,
    semilla: u64,
    tamano: f32,
    /// Fotogramas por segundo de las animaciones (menos = menos consumo)
    fps: u32,
    siempre_encima: bool,
    /// Decorado guardado de cada estilo: [Real, Actual, Caricatura]
    decorados: [Decorado; 3],

    #[serde(skip)]
    estilo_previo: Option<EstiloArbol>,
    #[serde(skip)]
    mostrar_opciones: bool,
    #[serde(skip)]
    cerrar: bool,
    /// Modo captura (ARBOLITO_CAPTURA): genera las imágenes del README
    #[serde(skip)]
    captura: Option<Captura>,
    #[serde(skip)]
    tamano_aplicado: f32,
    #[serde(skip)]
    encima_aplicado: Option<bool>,
    #[serde(skip)]
    cache: Option<(ClaveCache, Vec<Shape>, Option<egui::TextureHandle>)>,
    #[serde(skip)]
    arrastre: Option<Pos2>,
    /// Los clics atraviesan la ventana (cursor sobre zona transparente)
    #[serde(skip)]
    paso_raton: bool,
    /// El menú del clic derecho está abierto
    #[serde(skip)]
    menu_abierto: bool,
    /// Posición de la ventana de opciones, fijada al abrirla
    #[serde(skip)]
    pos_opciones: Option<Pos2>,
    /// Ventanita "Acerca de" abierta
    #[serde(skip)]
    mostrar_acerca: bool,
    /// Momento (segundos) en que toca devolver memoria a Windows
    #[serde(skip)]
    proximo_recorte: f64,
    #[serde(skip)]
    estaba_minimizada: bool,
}

impl Default for App {
    fn default() -> Self {
        let mut app = Self {
            estilo: EstiloArbol::Real,
            color_arbol: ColorArbol::Verde,
            color_propio: [40, 120, 170],
            estrella: true,
            esferas: true,
            cantidad_esferas: 22,
            color_adornos: ColorAdornos::Multicolor,
            monos: true,
            bastones: false,
            guirnalda: true,
            estilo_guirnalda: EstiloGuirnalda::Espumillon,
            color_guirnalda: ColorGuirnalda::Dorada,
            cantidad_guirnalda: 1,
            giro_guirnalda: 108.0,
            orientacion_guirnalda: OrientacionGuirnalda::EspiralDerecha,
            regalos: true,
            falda: true,
            nieve_ramas: false,
            nieve_cae: false,
            nieve_acumula: true,
            pinas: false,
            modo_luces: ModoLuces::CicloColor,
            color_luces: ColorLuces::Calidas,
            velocidad: 2.08,
            cantidad_luces: 20,
            semilla: 4,
            tamano: 715.0,
            fps: 20,
            siempre_encima: true,
            decorados: [
                Decorado::por_defecto(EstiloArbol::Real),
                Decorado::por_defecto(EstiloArbol::Actual),
                Decorado::por_defecto(EstiloArbol::Caricatura),
            ],
            estilo_previo: None,
            mostrar_opciones: false,
            cerrar: false,
            captura: None,
            tamano_aplicado: 0.0,
            encima_aplicado: None,
            cache: None,
            arrastre: None,
            paso_raton: false,
            menu_abierto: false,
            pos_opciones: None,
            mostrar_acerca: false,
            proximo_recorte: 3.0,
            estaba_minimizada: false,
        };
        // Los campos activos empiezan con el decorado predeterminado del estilo
        Decorado::por_defecto(app.estilo).aplicar(&mut app);
        app
    }
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        aplicar_estilo(&cc.egui_ctx);
        let mut app: Self = cc
            .storage
            .and_then(|s| eframe::get_value(s, eframe::APP_KEY))
            .unwrap_or_default();
        app.sanear();
        if let Some(dir) = std::env::var_os("ARBOLITO_CAPTURA") {
            app = App { captura: Some(Captura { dir: dir.into(), paso: 0, listo_en: 3.0, pedida: false, desplazar: 0.0, panel: false }), ..App::default() };
            app.siempre_encima = false;
            app.decorados[indice(EstiloArbol::Real)].saneado().aplicar(&mut app);
        }
        app
    }

    /// Modo captura: prepara cada escena, espera a que se pinte y pide la imagen.
    fn avanzar_captura(&mut self, ctx: &egui::Context) {
        let Some(c) = &mut self.captura else { return };
        ctx.request_repaint();
        let ahora = ctx.input(|i| i.time);
        if c.pedida || ahora < c.listo_en {
            return;
        }
        // (estilo, color, luces, opciones abiertas, desplazamiento)
        let escenas: [(EstiloArbol, ColorArbol, ModoLuces, bool, f32); 6] = [
            (EstiloArbol::Real, ColorArbol::Verde, ModoLuces::CicloColor, false, 0.0),
            (EstiloArbol::Actual, ColorArbol::Verde, ModoLuces::Parpadeo, false, 0.0),
            (EstiloArbol::Caricatura, ColorArbol::Verde, ModoLuces::OndaArcoiris, false, 0.0),
            (EstiloArbol::Real, ColorArbol::Personalizado, ModoLuces::Fijas, false, 0.0),
            (EstiloArbol::Real, ColorArbol::Verde, ModoLuces::CicloColor, true, 0.0),
            (EstiloArbol::Real, ColorArbol::Verde, ModoLuces::CicloColor, true, 760.0),
        ];
        let Some(&(estilo, color, luces, opciones, desplazar)) = escenas.get(c.paso) else {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        };
        if self.estilo != estilo || self.color_arbol != color || self.modo_luces != luces || c.panel != opciones || c.desplazar != desplazar {
            // aplicar la escena y dejar 2,5 s para que se genere y se pinte
            c.desplazar = desplazar;
            c.listo_en = ahora + 2.5;
            self.estilo = estilo;
            self.color_arbol = color;
            self.modo_luces = luces;
            if opciones && !c.panel {
                ctx.send_viewport_cmd(ViewportCommand::InnerSize(vec2(380.0, 860.0)));
            }
            c.panel = opciones;
            if color == ColorArbol::Personalizado {
                self.color_propio = [30, 110, 160];
            }
            return;
        }
        c.pedida = true;
        ctx.send_viewport_cmd(ViewportCommand::Screenshot);
    }

    /// Guarda la imagen pedida cuando llega (en la ventana que corresponda).
    fn recoger_captura(&mut self, ctx: &egui::Context, id: ViewportId) {
        let Some(c) = &mut self.captura else { return };
        let imagen = ctx.input(|i| {
            i.raw.events.iter().find_map(|e| match e {
                // solo se pide una imagen a la vez: vale venga por donde venga
                egui::Event::Screenshot { viewport_id, image, .. } if *viewport_id == id || c.pedida => Some(image.clone()),
                _ => None,
            })
        });
        let Some(img) = imagen else { return };
        let nombres = ["arbol-real", "arbol-actual", "arbol-caricatura", "arbol-color-propio", "opciones-1", "opciones-2"];
        // El árbol se compone sobre un cielo nocturno (la ventana es transparente);
        // la ventana de opciones ya es opaca y se guarda tal cual.
        let alto = img.size[1].max(1) as f32;
        let bytes: Vec<u8> = img
            .pixels
            .iter()
            .enumerate()
            .flat_map(|(i, p)| {
                let [r, g, b, a] = p.to_array();
                if id != ViewportId::ROOT {
                    return [r, g, b, 255];
                }
                let fondo = mezclar(rgb(14, 22, 48), rgb(40, 58, 100), (i / img.size[0]) as f32 / alto);
                let k = 1.0 - a as f32 / 255.0;
                let m = |c: u8, f: u8| (c as f32 + f as f32 * k).min(255.0) as u8;
                [m(r, fondo.r()), m(g, fondo.g()), m(b, fondo.b()), 255]
            })
            .collect();
        if let Some(pm) = tiny_skia::IntSize::from_wh(img.size[0] as u32, img.size[1] as u32).and_then(|t| tiny_skia::Pixmap::from_vec(bytes, t)) {
            let _ = pm.save_png(c.dir.join(format!("{}.png", nombres[c.paso.min(5)])));
        }
        c.paso += 1;
        c.pedida = false;
        c.listo_en = ctx.input(|i| i.time) + 0.5;
    }

    /// Valida la configuración cargada: un archivo dañado o editado a mano
    /// no debe poder colgar el programa ni reservar memoria sin límite.
    fn sanear(&mut self) {
        let num = |v: f32, min: f32, max: f32, defecto: f32| if v.is_finite() { v.clamp(min, max) } else { defecto };
        self.tamano = num(self.tamano, 300.0, 1000.0, 715.0);
        self.velocidad = num(self.velocidad, 0.2, 3.0, 1.0);
        self.cantidad_luces = self.cantidad_luces.clamp(20, 160);
        self.fps = self.fps.clamp(5, 60);
        Decorado::de(self).saneado().aplicar(self);
        for d in &mut self.decorados {
            *d = d.saneado();
        }
    }

    /// ¿Hay algo moviéndose? Si no, no se repinta (consumo casi nulo).
    /// ¿El punto (coordenadas normalizadas del lienzo) cae sobre algo visible?
    fn sobre_arbol(&self, x: f32, y: f32) -> bool {
        let m = 0.015; // pequeño margen para no "perder" el árbol en los bordes
        let copa = (CIMA - m..=BASE + m).contains(&y) && (x - 0.5).abs() <= envolvente(y) + m;
        let estrella = self.estrella && (x - 0.5).hypot(y - 0.068) <= 0.07;
        let tronco = (0.46..=0.54).contains(&x) && (0.75..=0.89).contains(&y);
        let falda = self.falda && ((x - 0.5) / 0.34).powi(2) + ((y - 0.888) / 0.055).powi(2) <= 1.0;
        let regalos = self.regalos
            && [(0.20, 0.835, 0.13, 0.085), (0.63, 0.825, 0.14, 0.095), (0.40, 0.875, 0.11, 0.065)]
                .iter()
                .any(|&(bx, by, w, h)| (bx - m..=bx + w + 0.03).contains(&x) && (by - 0.035..=by + h + m).contains(&y));
        copa || estrella || tronco || falda || regalos
    }

    /// Deja pasar los clics por las zonas transparentes de la ventana.
    /// Con el paso activado la ventana no recibe el ratón, así que la posición
    /// se consulta a Windows y se revisa con un repintado periódico.
    fn actualizar_paso_raton(&mut self, ctx: &egui::Context) {
        let ventana = ctx.input(|i| i.viewport().outer_rect);
        let ppp = ctx.input(|i| i.viewport().native_pixels_per_point).unwrap_or(1.0);
        let (Some(ventana), Some(c)) = (ventana, cursor_global()) else { return };
        let local = c / ppp - ventana.min.to_vec2();
        let dentro = ctx.screen_rect().contains(local);

        let pasar = if self.arrastre.is_some() || self.menu_abierto || ctx.input(|i| i.pointer.any_down()) {
            false
        } else if !dentro {
            true
        } else {
            let l = Lienzo::new(ctx.screen_rect());
            let n = (local - l.origen) / l.lado;
            !self.sobre_arbol(n.x, n.y)
        };
        if pasar != self.paso_raton {
            ctx.send_viewport_cmd(ViewportCommand::MousePassthrough(pasar));
            self.paso_raton = pasar;        }
        // Vigilar el cursor: rápido si está encima de la ventana, despacio si no
        if self.arrastre.is_none() {
            ctx.request_repaint_after(Duration::from_millis(if dentro { 80 } else { 300 }));
        }
    }

    fn animado(&self) -> bool {
        let luces = !matches!(self.modo_luces, ModoLuces::Apagadas | ModoLuces::Fijas);
        let destellos = self.guirnalda && self.estilo_guirnalda == EstiloGuirnalda::Espumillon;
        let estrella = self.estrella && (self.estilo == EstiloArbol::Real || self.modo_luces != ModoLuces::Apagadas);
        luces || destellos || estrella || self.nieve_cae
    }

    fn color_adorno(&self, i: usize) -> Color32 {
        match self.color_adornos {
            ColorAdornos::Multicolor => {
                let (r, g, b) = PALETA[i % PALETA.len()];
                rgb(r, g, b)
            }
            ColorAdornos::Rojo => rgb(190, 20, 35),
            ColorAdornos::Dorado => rgb(225, 170, 35),
            ColorAdornos::Plateado => rgb(200, 205, 218),
            ColorAdornos::Azul => rgb(35, 85, 215),
        }
    }

    fn color_luz(&self, i: usize, n: usize, t: f32) -> Color32 {
        match self.color_luces {
            ColorLuces::Multicolor => {
                let (r, g, b) = PALETA[i % PALETA.len()];
                mezclar(rgb(r, g, b), Color32::WHITE, 0.15)
            }
            ColorLuces::Calidas => rgb(255, 196, 95),
            ColorLuces::Blancas => rgb(235, 245, 255),
            ColorLuces::Azules => rgb(80, 155, 255),
            ColorLuces::Arcoiris => {
                let h = (i as f32 / n.max(1) as f32 + t * 0.15 * self.velocidad).fract();
                egui::ecolor::Hsva::new(h, 0.85, 1.0, 1.0).into()
            }
        }
    }

    /// Brillo (0..1) y color de cada luz según el efecto elegido.
    /// `s` = posición vertical en la espiral (0 = punta, 1 = base).
    fn efecto_luz(&self, i: usize, n: usize, fase: f32, t: f32) -> (f32, Color32) {
        let v = self.velocidad;
        let s = (i as f32 + 0.5) / n.max(1) as f32;
        let base = self.color_luz(i, n, t);
        match self.modo_luces {
            ModoLuces::CicloColor => (1.0, hsv(t * 0.08 * v, 0.9, 1.0)),
            ModoLuces::Espectro => {
                let h = i as f32 / n.max(1) as f32 * 3.0 + t * 0.03 * v;
                (0.85 + 0.15 * (t * 3.0 + fase * 30.0).sin(), hsv(h, 0.9, 1.0))
            }
            ModoLuces::OndaArcoiris => (1.0, hsv(s * 1.5 - t * 0.25 * v, 0.95, 1.0)),
            ModoLuces::Aurora => {
                let h = 0.42 + 0.18 * (s * 7.0 - t * 0.6 * v).sin() + 0.07 * (i as f32 * 0.7 + t * 1.3 * v).sin();
                let b = 0.55 + 0.45 * (s * 9.0 + t * 0.9 * v + fase * 2.0).sin().abs();
                (b, hsv(h, 0.8, 1.0))
            }
            ModoLuces::Degradado => {
                let k = (s + 0.15 * (t * 0.4 * v).sin()).clamp(0.0, 1.0);
                (1.0, mezclar(rgb(255, 210, 70), rgb(220, 20, 50), k))
            }
            ModoLuces::Transicion => {
                let x = t * 0.25 * v;
                let k = x.floor() as usize;
                let (a, b) = (PALETA[k % PALETA.len()], PALETA[(k + 1) % PALETA.len()]);
                let f = x.fract();
                let f = f * f * (3.0 - 2.0 * f);
                (1.0, mezclar(rgb(a.0, a.1, a.2), rgb(b.0, b.1, b.2), f))
            }
            _ => (self.brillo_luz(i, s, fase, t), base),
        }
    }

    fn brillo_luz(&self, i: usize, s: f32, fase: f32, t: f32) -> f32 {
        let v = self.velocidad;
        match self.modo_luces {
            ModoLuces::Pulso => {
                let x = (t * v * 1.6).fract();
                (1.0 - x * 3.0).max(0.08)
            }
            ModoLuces::Destellos => {
                let x = (t * v * 0.9 + fase * 37.0).sin().max(0.0).powi(24);
                0.18 + 0.82 * x
            }
            ModoLuces::Cascada => {
                let d = (s * 4.0 - t * v * 0.8).rem_euclid(1.0);
                (1.0 - d * 2.2).clamp(0.1, 1.0)
            }
            ModoLuces::Apagadas => 0.0,
            ModoLuces::Fijas => 1.0, // estáticas: no necesitan repintar
            ModoLuces::Parpadeo => {
                let x = (t * v * 2.5 + fase * 2.0 * PI).sin();
                ((x + 0.3) * 4.0).clamp(0.0, 1.0)
            }
            ModoLuces::Secuencia => {
                let paso = t * v * 6.0;
                let d = ((i as f32 + paso) % 3.0) / 3.0;
                (1.0 - d * 2.5).clamp(0.12, 1.0)
            }
            ModoLuces::Respirar => 0.5 + 0.5 * (t * v * 2.0 + i as f32 * 0.35).sin(),
            _ => 1.0,
        }
    }

    fn panel(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("🎄").size(30.0));
            ui.vertical(|ui| {
                ui.label(egui::RichText::new("Arbolito navideño").size(20.0).strong().color(Color32::WHITE));
                ui.label(egui::RichText::new(format!("Personaliza tu adorno · v{}", env!("CARGO_PKG_VERSION"))).size(12.0).color(GRIS));
            });
        });
        ui.add_space(10.0);

        tarjeta(ui, "🌲", "Árbol", |ui| {
            ui.label(sub("Estilo"));
            segmentado(
                ui,
                &mut self.estilo,
                &[(EstiloArbol::Real, "Real"), (EstiloArbol::Actual, "Actual"), (EstiloArbol::Caricatura, "Caricatura")],
            );
            ui.label(sub("Color"));
            segmentado(
                ui,
                &mut self.color_arbol,
                &[
                    (ColorArbol::Verde, "Verde"),
                    (ColorArbol::Blanco, "Blanco"),
                    (ColorArbol::Negro, "Negro"),
                    (ColorArbol::Personalizado, "Propio"),
                ],
            );
            if self.color_arbol == ColorArbol::Personalizado {
                ui.horizontal(|ui| {
                    ui.label(sub("Elige el color"));
                    ui.color_edit_button_srgb(&mut self.color_propio);
                });
            }
            ui.label(sub("Tamaño"));
            ui.add(egui::Slider::new(&mut self.tamano, 300.0..=1000.0).suffix(" px"));
            fila_toggle(ui, "Siempre encima", &mut self.siempre_encima);
        });

        tarjeta(ui, "🎁", "Decorado", |ui| {
            fila_toggle(ui, "Estrella", &mut self.estrella);
            fila_toggle(ui, "Esferas", &mut self.esferas);
            if self.esferas {
                ui.add(egui::Slider::new(&mut self.cantidad_esferas, 1..=50).text("cantidad"));
            }
            fila_toggle(ui, "Moños", &mut self.monos);
            fila_toggle(ui, "Bastones de caramelo", &mut self.bastones);
            fila_toggle(ui, "Guirnalda", &mut self.guirnalda);
            if self.guirnalda {
                segmentado(
                    ui,
                    &mut self.estilo_guirnalda,
                    &[
                        (EstiloGuirnalda::Espumillon, "Espumillón"),
                        (EstiloGuirnalda::Perlas, "Perlas"),
                        (EstiloGuirnalda::Cinta, "Cinta"),
                    ],
                );
                egui::ComboBox::new("color_guirnalda", "")
                    .width(ui.available_width() - 8.0)
                    .selected_text(format!("Color: {}", self.color_guirnalda.nombre()))
                    .show_ui(ui, |ui| {
                        for c in [
                            ColorGuirnalda::Dorada,
                            ColorGuirnalda::Plateada,
                            ColorGuirnalda::Roja,
                            ColorGuirnalda::Verde,
                            ColorGuirnalda::Azul,
                            ColorGuirnalda::Multicolor,
                        ] {
                            ui.selectable_value(&mut self.color_guirnalda, c, c.nombre());
                        }
                    });
                ui.label(sub("Orientación"));
                segmentado(
                    ui,
                    &mut self.orientacion_guirnalda,
                    &[
                        (OrientacionGuirnalda::EspiralDerecha, "↗ Espiral"),
                        (OrientacionGuirnalda::EspiralIzquierda, "↖ Espiral"),
                        (OrientacionGuirnalda::Horizontal, "↔ Anillos"),
                    ],
                );
                ui.label(sub("Cantidad"));
                ui.add(egui::Slider::new(&mut self.cantidad_guirnalda, 1..=5));
                ui.label(sub("Posición (giro)"));
                ui.add(egui::Slider::new(&mut self.giro_guirnalda, 0.0..=360.0).suffix("°"));
            }
            fila_toggle(ui, "Regalos", &mut self.regalos);
            fila_toggle(ui, "Falda del árbol", &mut self.falda);
            fila_toggle(ui, "Nieve en las ramas", &mut self.nieve_ramas);
            fila_toggle(ui, "Nieve cayendo", &mut self.nieve_cae);
            if self.nieve_cae {
                fila_toggle(ui, "Nieve que se acumula", &mut self.nieve_acumula);
            }
            fila_toggle(ui, "Piñas y bayas", &mut self.pinas);
            ui.label(sub("Color de adornos"));
            egui::ComboBox::new("color_adornos", "")
                .width(ui.available_width() - 8.0)
                .selected_text(self.color_adornos.nombre())
                .show_ui(ui, |ui| {
                    for c in [
                        ColorAdornos::Multicolor,
                        ColorAdornos::Rojo,
                        ColorAdornos::Dorado,
                        ColorAdornos::Plateado,
                        ColorAdornos::Azul,
                    ] {
                        ui.selectable_value(&mut self.color_adornos, c, c.nombre());
                    }
                });
            let ancho = ui.available_width();
            if ui.add(egui::Button::new("🔀  Reacomodar adornos").min_size(vec2(ancho, 30.0))).clicked() {
                self.semilla = self.semilla.wrapping_add(1);
            }
        });

        tarjeta(ui, "💡", "Luces", |ui| {
            ui.label(sub("Efecto"));
            egui::ComboBox::new("modo_luces", "")
                .width(ui.available_width() - 8.0)
                .height(400.0)
                .selected_text(self.modo_luces.nombre())
                .show_ui(ui, |ui| {
                    for m in MODOS {
                        ui.selectable_value(&mut self.modo_luces, m, m.nombre());
                    }
                });
            if self.modo_luces.color_propio() {
                ui.label(sub("Este efecto usa sus propios colores."));
            } else {
                ui.label(sub("Color"));
                egui::ComboBox::new("color_luces", "")
                    .width(ui.available_width() - 8.0)
                    .selected_text(self.color_luces.nombre())
                    .show_ui(ui, |ui| {
                        for c in [
                            ColorLuces::Multicolor,
                            ColorLuces::Calidas,
                            ColorLuces::Blancas,
                            ColorLuces::Azules,
                            ColorLuces::Arcoiris,
                        ] {
                            ui.selectable_value(&mut self.color_luces, c, c.nombre());
                        }
                    });
            }
            ui.label(sub("Velocidad"));
            ui.add(egui::Slider::new(&mut self.velocidad, 0.2..=3.0));
            ui.label(sub("Cantidad"));
            ui.add(egui::Slider::new(&mut self.cantidad_luces, 20..=160));
        });

        tarjeta(ui, "⚡", "Rendimiento", |ui| {
            ui.label(sub("Fluidez de las animaciones"));
            segmentado(ui, &mut self.fps, &[(10, "Ahorro"), (20, "Normal"), (30, "Fluido")]);
            ui.label(sub("Menos fluidez = menos consumo de CPU y batería. Con luces fijas o apagadas y sin nieve cayendo, casi no consume."));
        });

        tarjeta(ui, "ℹ", "Acerca de", acerca_de);

        let ancho = (ui.available_width() - 8.0) / 2.0;
        ui.horizontal(|ui| {
            if ui.add(egui::Button::new("↺  Restablecer").min_size(vec2(ancho, 34.0))).clicked() {
                let tam = self.tamano;
                *self = App::default();
                self.tamano = tam;
                self.mostrar_opciones = true;
            }
            let cerrar = egui::Button::new(egui::RichText::new("✖  Cerrar").color(Color32::WHITE))
                .fill(ROJO)
                .min_size(vec2(ancho, 34.0));
            if ui.add(cerrar).clicked() {
                self.cerrar = true;
            }
        });
        ui.add_space(6.0);
    }

    fn actualizar_cache(&mut self, rect: Rect, ctx: &egui::Context) {
        let clave = ClaveCache {
            estilo: self.estilo,
            color: self.color_arbol,
            propio: self.color_propio,
            nieve: self.nieve_ramas,
            rect: [rect.min.x as i32, rect.min.y as i32, rect.max.x as i32, rect.max.y as i32],
        };
        if self.cache.as_ref().map(|c| c.0) != Some(clave) {
            let l = Lienzo::new(rect);
            let (formas, textura) = generar_arbol(&l, self.estilo, self.color_arbol, self.propio(), self.nieve_ramas, rect, ctx);
            self.cache = Some((clave, formas, textura));
            // tras generar el árbol quedan búferes temporales: liberar en 2 s
            self.proximo_recorte = ctx.input(|i| i.time) + 2.0;
        }
    }

    /// Nieve que se va acumulando en las ramas, los regalos y el suelo.
    /// Ciclo de 2 minutos: crece 100 s, se mantiene 10 s y se derrite en 10 s.
    fn propio(&self) -> Color32 {
        let [r, g, b] = self.color_propio;
        rgb(r, g, b)
    }

    fn nivel_nieve(t: f32) -> Option<(f32, f32)> {
        const CICLO: f32 = 120.0;
        let s = t % CICLO;
        let nivel = (s / 100.0).min(1.0); // 0 = nada, 1 = máximo
        let opacidad = if s < 110.0 { 1.0 } else { 1.0 - (s - 110.0) / 10.0 };
        (nivel >= 0.02 && opacidad > 0.0).then_some((nivel, opacidad))
    }

    /// Franjas de nieve (centro, dirección, largo, grosor, umbral, al fondo)
    /// posadas sobre las ramas según la forma de cada estilo, alrededor de todo el árbol.
    fn sitios_nieve(&self) -> Vec<FranjaNieve> {
        let mut rng = Rng::new(4242);
        let mut v = Vec::with_capacity(160);
        match self.estilo {
            // Sobre las ramas, con el mismo modelo de rama que generar_real.
            // Ramas de delante y también las de los lados y el contorno.
            EstiloArbol::Real => {
                while v.len() < 130 {
                    let (r1, r2, r3, r4, r5) = (rng.f(), rng.f(), rng.f(), rng.f(), rng.f());
                    let y = CIMA + 0.05 + r1.sqrt() * (BASE - CIMA - 0.07);
                    let phi = r2 * 2.0 * PI;
                    let (sx, cz) = (phi.sin(), phi.cos());
                    // las de atrás solo se ven asomando por los lados
                    // y las que apuntan hacia quien mira darían franjas verticales
                    if (cz < 0.0 && sx.abs() < 0.8) || sx.abs() < 0.35 {
                        continue;
                    }
                    let largo = envolvente(y) * (0.75 + 0.2 * r3);
                    let t = 0.5 + 0.4 * r4;
                    let caida = 0.23;
                    let x = 0.5 + t * largo * sx;
                    let yy = y + t * largo * caida - t * t * largo * 0.12;
                    let dir = vec2(largo * sx, largo * (caida - 0.24 * t)).normalized();
                    v.push(FranjaNieve { x, y: yy, dir, largo: 0.028 + 0.025 * r5, grosor: 0.0055 + 0.003 * r3, umbral: r5 * 0.75, fondo: cz < 0.0 });
                }
            }
            // Sobre las agujas de cada piso, más en los bordes
            EstiloArbol::Actual => {
                for _ in 0..130 {
                    let (r1, r2, r3, r4, r5) = (rng.f(), rng.f(), rng.f(), rng.f(), rng.f());
                    let k = (r1.sqrt() * PISOS).min(PISOS - 0.01).floor();
                    let y = CIMA + (k + 0.3 + 0.6 * r3) / PISOS * (BASE - CIMA);
                    let lado = if r2 < 0.5 { -1.0 } else { 1.0 };
                    let u = lado * (r4 * 2.0 - 1.0).abs().sqrt(); // sesgo hacia los bordes
                    let x = 0.5 + u * medio_ancho(y) * 0.9;
                    let caida = 0.25 + 0.3 * (1.0 - u.abs());
                    let dir = vec2(lado * caida.cos(), caida.sin());
                    v.push(FranjaNieve { x, y, dir, largo: 0.024 + 0.022 * r5, grosor: 0.005 + 0.003 * r3, umbral: r5 * 0.75, fondo: false });
                }
            }
            // A lo largo de los lados visibles de cada triángulo
            EstiloArbol::Caricatura => {
                let pisos: [(f32, f32, f32); 4] = [(0.075, 0.30, 0.15), (0.19, 0.46, 0.21), (0.33, 0.63, 0.265), (0.48, 0.80, 0.31)];
                let mut tapa = 0.0_f32; // hasta dónde tapa el piso de arriba
                for &(y0, y1, w) in &pisos {
                    let desde = ((tapa + 0.03 - y0) / (y1 - y0)).clamp(0.15, 0.9);
                    for i in 0..8 {
                        let (r1, r2) = (rng.f(), rng.f());
                        let f = desde + (0.95 - desde) * ((i / 2) as f32 + 0.5) / 4.0;
                        let lado = if i % 2 == 0 { 1.0 } else { -1.0 };
                        let dir = vec2(lado * w, y1 - y0).normalized();
                        let (x, y) = (0.5 + lado * w * f, y0 + (y1 - y0) * f);
                        v.push(FranjaNieve { x, y, dir, largo: 0.05 + 0.02 * r1, grosor: 0.008, umbral: r2 * 0.75, fondo: false });
                    }
                    tapa = y1;
                }
            }
        }
        v
    }

    /// Nieve acumulada en las ramas y encima de los regalos (va delante del árbol).
    fn dibujar_acumulacion(&self, painter: &egui::Painter, l: &Lienzo, t: f32) {
        let Some((nivel, opacidad)) = Self::nivel_nieve(t) else { return };
        let blanco = con_alpha(rgb(248, 250, 255), 0.95 * opacidad);
        let sombra = con_alpha(rgb(190, 204, 225), 0.85 * opacidad);
        // Cada copo tiene su umbral: aparece cuando el nivel lo supera y luego engorda
        let crecer = |umbral: f32| ((nivel - umbral) / 0.25).clamp(0.0, 1.0);

        // Cada franja es un montoncito alargado encima de la rama: plano por
        // debajo (apoyado) y abombado por arriba, grueso en el centro y fino en
        // las puntas. Un solo polígono por franja para gastar poca CPU.
        let fondo = con_alpha(rgb(205, 214, 230), 0.9 * opacidad);
        let mut sombras = Vec::new();
        let mut copos = Vec::new();
        for f in self.sitios_nieve() {
            let g = crecer(f.umbral);
            if g <= 0.0 {
                continue;
            }
            let largo = l.s(f.largo) * (0.45 + 0.55 * g);
            let grosor = l.s(f.grosor) * (0.35 + 0.65 * g);
            let c = l.p(f.x, f.y);
            // "arriba" perpendicular a la rama
            let mut arriba = vec2(f.dir.y, -f.dir.x);
            if arriba.y > 0.0 {
                arriba = -arriba;
            }
            let n = 8;
            let mut pts = Vec::with_capacity(n + 3);
            for k in 0..=n {
                let u = k as f32 / n as f32;
                pts.push(c + f.dir * (largo * (u - 0.5)) + arriba * (grosor * (u * PI).sin()));
            }
            pts.push(c + f.dir * (largo * 0.4) - arriba * (grosor * 0.25));
            pts.push(c - f.dir * (largo * 0.4) - arriba * (grosor * 0.25));
            let desplazado: Vec<Pos2> = pts.iter().map(|&p| p - arriba * (grosor * 0.3)).collect();
            sombras.push(Shape::convex_polygon(desplazado, sombra, Stroke::NONE));
            copos.push(Shape::convex_polygon(pts, if f.fondo { fondo } else { blanco }, Stroke::NONE));
        }
        painter.extend(sombras);
        painter.extend(copos);

        if self.regalos {
            let g = crecer(0.15);
            if g > 0.0 {
                for &(x, y, w) in &[(0.20, 0.835, 0.13), (0.63, 0.825, 0.14), (0.40, 0.875, 0.11)] {
                    let alto = 0.004 + 0.010 * g;
                    let caja = Rect::from_min_max(l.p(x, y - alto), l.p(x + w + 0.02, y + 0.002));
                    painter.rect_filled(caja, l.s(alto * 0.5), blanco);
                }
            }
        }
    }

    /// Manto de nieve en el suelo: se pinta antes que la falda y los regalos,
    /// para que queden apoyados encima.
    fn dibujar_suelo_nevado(&self, painter: &egui::Painter, l: &Lienzo, t: f32) {
        let Some((nivel, opacidad)) = Self::nivel_nieve(t) else { return };
        let g = nivel.sqrt();
        let blanco = con_alpha(rgb(248, 250, 255), 0.95 * opacidad);
        let sombra = con_alpha(rgb(190, 204, 225), 0.85 * opacidad);
        let c = l.p(0.5, 0.915);
        let rx = l.s(0.20 + 0.20 * g);
        let ry = l.s(0.015 + 0.025 * g);
        painter.add(Shape::convex_polygon(elipse(c + vec2(0.0, ry * 0.25), rx, ry), sombra, Stroke::NONE));
        painter.add(Shape::convex_polygon(elipse(c, rx * 0.97, ry * 0.85), blanco, Stroke::NONE));
        // Montículos repartidos por todo el contorno (delante, a los lados y detrás)
        for i in 0..12 {
            let a = i as f32 / 12.0 * 2.0 * PI + 0.3;
            let p = c + vec2(a.cos() * rx * 0.8, a.sin() * ry * 0.7 - ry * 0.25);
            let r = ry * (0.55 + 0.25 * ((i * 7 % 5) as f32 / 5.0));
            painter.add(Shape::convex_polygon(elipse(p, r * 1.8, r * 0.75), blanco, Stroke::NONE));
        }
    }

    fn dibujar(&self, painter: &egui::Painter, rect: Rect, t: f32) {
        let l = Lienzo::new(rect);
        // Los adornos se dibujan a juego con el estilo del árbol
        let toon = self.estilo == EstiloArbol::Caricatura;
        let real = self.estilo == EstiloArbol::Real;
        let tinta = rgb(20, 20, 25);
        let borde = if toon { Stroke::new(l.s(0.004).max(1.5), tinta) } else { Stroke::NONE };

        if self.nieve_cae && self.nieve_acumula {
            self.dibujar_suelo_nevado(painter, &l, t);
        }

        // Falda del árbol
        if self.falda {
            let c = l.p(0.5, 0.885);
            painter.add(Shape::convex_polygon(elipse(c + vec2(0.0, 3.0), l.s(0.33), l.s(0.045)), rgb(235, 238, 245), borde));
            painter.add(Shape::convex_polygon(elipse(c, l.s(0.30), l.s(0.035)), rgb(150, 15, 30), borde));
            if !toon {
                painter.add(Shape::convex_polygon(elipse(c - vec2(l.s(0.03), l.s(0.006)), l.s(0.18), l.s(0.018)), rgb(185, 30, 45), Stroke::NONE));
            }
        }

        // Tronco
        painter.rect_filled(Rect::from_min_max(l.p(0.47, 0.76), l.p(0.53, 0.885)), 2.0, rgb(95, 58, 30));
        painter.rect_filled(Rect::from_min_max(l.p(0.47, 0.76), l.p(0.49, 0.885)), 0.0, rgb(70, 40, 20));
        painter.rect_filled(Rect::from_min_max(l.p(0.51, 0.76), l.p(0.52, 0.885)), 0.0, rgb(120, 78, 42));

        // Luces (preparar posiciones en espiral)
        // En estilo Real: muchas luces pequeñas repartidas por toda la superficie
        let n = if real { self.cantidad_luces * 3 } else { self.cantidad_luces };
        let mut rng = Rng::new(777);
        let luces: Vec<(Pos2, f32, f32, usize)> = (0..n)
            .map(|i| {
                let u = (i as f32 + 0.5) / n as f32;
                let (x, y, z) = if real {
                    let y = CIMA + 0.02 + u.sqrt() * (BASE - CIMA - 0.04);
                    let phi = rng.f() * 2.0 * PI;
                    let rad = envolvente(y) * (0.55 + 0.27 * rng.f());
                    (0.5 + rad * phi.sin(), y + 0.01 * rng.f(), phi.cos())
                } else {
                    espiral(u, 7.5, 0.0)
                };
                (l.p(x, y), z, rng.f(), i)
            })
            .collect();
        let r = l.s(if real { 0.0055 } else { 0.0085 });

        // Luces de atrás: solo un resplandor que asoma entre las ramas
        for &(p, z, fase, i) in luces.iter().filter(|q| q.1 < 0.0) {
            let (b, col) = self.efecto_luz(i, n, fase, t);
            if b > 0.05 {
                // acercar al centro para que no asome fuera de la silueta
                let cx = l.p(0.5, 0.0).x;
                let pb = pos2(cx + (p.x - cx) * 0.75, p.y);
                resplandor(painter, pb, r * 3.0, col, 0.35 * b * (1.0 + z));
            }
        }

        // Agujas (cacheadas)
        if let Some((_, formas, _)) = &self.cache {
            painter.extend(formas.iter().cloned());
        }

        // Guirnalda en espiral (solo la parte de delante)
        if self.guirnalda {
            // Trazado de cada guirnalda según cantidad, giro y orientación
            let cant = self.cantidad_guirnalda.max(1);
            let giro = self.giro_guirnalda.to_radians();
            let lineas: Vec<Vec<(f32, f32, f32)>> = (0..cant)
                .map(|g| match self.orientacion_guirnalda {
                    OrientacionGuirnalda::EspiralDerecha | OrientacionGuirnalda::EspiralIzquierda => {
                        let sentido = if self.orientacion_guirnalda == OrientacionGuirnalda::EspiralDerecha { 1.0 } else { -1.0 };
                        let fase = giro + g as f32 * 2.0 * PI / cant as f32;
                        (0..=320).map(|j| espiral(j as f32 / 320.0, 3.2 * sentido, fase)).collect()
                    }
                    OrientacionGuirnalda::Horizontal => {
                        // anillos horizontales con caídas (festones)
                        let s = (g as f32 + 1.0) / (cant as f32 + 1.0);
                        let y0 = CIMA + 0.03 + s * (BASE - CIMA - 0.05);
                        (0..=160)
                            .map(|j| {
                                let th = -PI + 2.0 * PI * j as f32 / 160.0 + giro;
                                let caida = 0.022 * (3.0 * th).sin().abs() * (0.5 + s);
                                let y = y0 + caida;
                                let hw = medio_ancho(y).min(envolvente(y) * 0.82);
                                (0.5 + hw * th.sin(), y, th.cos())
                            })
                            .collect()
                    }
                })
                .collect();
            let mut visibles: Vec<(usize, Pos2, Pos2, f32)> = Vec::new();
            let mut k = 0;
            for pts in &lineas {
                for w in pts.windows(2) {
                    if w[0].2 > 0.05 && w[1].2 > 0.05 {
                        visibles.push((k, l.p(w[0].0, w[0].1), l.p(w[1].0, w[1].1), w[0].2));
                    }
                    k += 1;
                }
            }
            let grosor = l.s(if real { 0.006 } else { 0.008 });
            // color (oscuro, claro) de cada tramo
            let tono = |k: usize| -> (Color32, Color32) {
                let (o, c) = match self.color_guirnalda {
                    ColorGuirnalda::Dorada => (rgb(140, 95, 15), rgb(255, 220, 110)),
                    ColorGuirnalda::Plateada => (rgb(115, 120, 132), rgb(242, 246, 252)),
                    ColorGuirnalda::Roja => (rgb(110, 10, 20), rgb(245, 70, 80)),
                    ColorGuirnalda::Verde => (rgb(15, 80, 35), rgb(110, 215, 125)),
                    ColorGuirnalda::Azul => (rgb(20, 40, 125), rgb(120, 170, 255)),
                    ColorGuirnalda::Multicolor => {
                        let (r, g, b) = PALETA[(k / 18) % PALETA.len()];
                        (escalar(rgb(r, g, b), 0.5), mezclar(rgb(r, g, b), Color32::WHITE, 0.3))
                    }
                };
                (o, c)
            };

            match self.estilo_guirnalda {
                EstiloGuirnalda::Espumillon | EstiloGuirnalda::Cinta => {
                    let cinta = self.estilo_guirnalda == EstiloGuirnalda::Cinta;
                    let base = if cinta { grosor * 2.2 } else { grosor };
                    if toon {
                        for &(_, pa, pb, _) in &visibles {
                            painter.line_segment([pa, pb], Stroke::new(base * 1.2 + borde.width * 2.0, tinta));
                        }
                    }
                    for &(k, pa, pb, z) in &visibles {
                        let (o, c) = tono(k);
                        let ancho = if toon { base * 1.2 } else { base * (0.6 + 0.4 * z) };
                        if cinta {
                            // cinta ancha con pliegues y brillo en el borde superior
                            let pliegue = if (k / 10) % 2 == 0 { 0.75 } else { 0.55 };
                            let col = if toon { c } else { mezclar(o, c, pliegue * (0.5 + 0.5 * z)) };
                            painter.line_segment([pa, pb], Stroke::new(ancho, col));
                            if !toon {
                                let arriba = vec2(0.0, -ancho * 0.3);
                                painter.line_segment([pa + arriba, pb + arriba], Stroke::new(ancho * 0.25, mezclar(c, Color32::WHITE, 0.4)));
                            }
                        } else {
                            let col = if toon { c } else { mezclar(o, c, z) };
                            painter.line_segment([pa, pb], Stroke::new(ancho, col));
                            if k % 5 == 0 {
                                let destello = 0.4 + 0.6 * ((t * 3.0 + k as f32 * 1.3).sin() * 0.5 + 0.5);
                                painter.circle_filled(pa - vec2(0.0, 1.0), l.s(0.0025), con_alpha(Color32::WHITE, destello * z));
                            }
                        }
                    }
                }
                EstiloGuirnalda::Perlas => {
                    let rp = grosor * 0.75;
                    // hilo fino
                    for &(_, pa, pb, _) in &visibles {
                        painter.line_segment([pa, pb], Stroke::new(1.0_f32, con_alpha(rgb(200, 200, 200), 0.5)));
                    }
                    for &(k, pa, _, z) in visibles.iter().filter(|v| v.0 % 4 == 0) {
                        let (o, c) = tono(k);
                        let r = rp * (0.75 + 0.25 * z);
                        if toon {
                            painter.circle_filled(pa, r, c);
                            painter.circle_stroke(pa, r, Stroke::new(1.2_f32, tinta));
                        } else {
                            painter.circle_filled(pa, r, mezclar(o, c, 0.55 + 0.45 * z));
                            painter.circle_filled(pa + vec2(-r * 0.35, -r * 0.35), r * 0.35, con_alpha(Color32::WHITE, 0.85));
                        }
                    }
                }
            }
        }

        // Esferas con volumen
        if self.esferas {
            let mut rng = Rng::new(self.semilla);
            let r = l.s(if real { 0.017 } else { 0.021 });
            for i in 0..self.cantidad_esferas {
                let (x, y) = punto_en_arbol(&mut rng);
                let c = l.p(x, y + 0.01);
                let col = self.color_adorno(i);
                if toon {
                    // plana con contorno, a juego con el dibujo
                    painter.circle_filled(c, r * 1.1, col);
                    painter.circle_stroke(c, r * 1.1, borde);
                    painter.circle_filled(c + vec2(-r * 0.4, -r * 0.4), r * 0.28, Color32::WHITE);
                    painter.rect(Rect::from_center_size(c - vec2(0.0, r * 1.15), vec2(r * 0.6, r * 0.4)), 1.0, rgb(255, 205, 40), borde);
                    continue;
                }
                painter.line_segment([c - vec2(0.0, r * 1.9), c - vec2(0.0, r)], Stroke::new(1.0_f32, rgb(170, 140, 60)));
                painter.circle_filled(c + vec2(r * 0.25, r * 0.35), r * 1.05, con_alpha(Color32::BLACK, 0.35));
                for k in 0..7 {
                    let q = k as f32 / 7.0;
                    let cc = c + vec2(-r * 0.35, -r * 0.35) * q;
                    let tono = if q < 0.5 { escalar(col, 0.45 + q * 1.1) } else { mezclar(col, Color32::WHITE, (q - 0.5) * 0.6) };
                    painter.circle_filled(cc, r * (1.0 - q * 0.85), tono);
                }
                painter.circle_filled(c + vec2(-r * 0.4, -r * 0.42), r * 0.18, con_alpha(Color32::WHITE, 0.9));
                painter.rect_filled(Rect::from_center_size(c - vec2(0.0, r * 0.95), vec2(r * 0.55, r * 0.35)), 1.0, rgb(215, 180, 80));
            }
        }

        // Piñas y bayas rojas
        if self.pinas {
            let mut rng = Rng::new(self.semilla.wrapping_mul(53).wrapping_add(3));
            let u = l.s(0.006);
            for _ in 0..12 {
                let (x, y) = punto_en_arbol(&mut rng);
                let c = l.p(x, y);
                // hojas de acebo
                for lado in [-1.0f32, 1.0] {
                    let p = c + vec2(lado * u * 2.2, u * 0.6);
                    painter.add(Shape::convex_polygon(
                        vec![p + vec2(-u * 1.6, 0.0), p + vec2(0.0, -u * 0.7), p + vec2(u * 1.6, 0.0), p + vec2(0.0, u * 0.7)],
                        rgb(25, 95, 40),
                        borde,
                    ));
                }
                if toon {
                    painter.add(Shape::convex_polygon(elipse(c + vec2(0.0, u * 1.7), u * 1.5, u * 2.4), tinta, Stroke::NONE));
                }
                // piña: escamas apiladas, más anchas arriba
                for k in 0..7 {
                    let q = k as f32 / 6.0;
                    let ancho = u * (1.3 - 0.75 * q);
                    let centro = c + vec2(0.0, q * u * 3.6);
                    let col = if k % 2 == 0 { rgb(110, 62, 30) } else { rgb(75, 40, 18) };
                    painter.add(Shape::convex_polygon(elipse(centro, ancho, u * 0.55), col, Stroke::NONE));
                    painter.circle_filled(centro + vec2(-ancho * 0.3, -u * 0.15), u * 0.18, rgb(150, 95, 50));
                }
                // bayas
                for (dx, dy) in [(-1.6f32, -0.9f32), (-0.6, -1.5), (0.5, -1.0)] {
                    let b = c + vec2(dx * u + u * 2.0, dy * u);
                    painter.circle_filled(b, u * 0.6, rgb(185, 15, 25));
                    if toon {
                        painter.circle_stroke(b, u * 0.6, Stroke::new(1.2_f32, tinta));
                    }
                    painter.circle_filled(b + vec2(-u * 0.2, -u * 0.2), u * 0.18, con_alpha(Color32::WHITE, 0.8));
                }
            }
        }

        // Moños
        if self.monos {
            let mut rng = Rng::new(self.semilla.wrapping_mul(31).wrapping_add(7));
            let s = l.s(0.019);
            for i in 0..8 {
                let (x, y) = punto_en_arbol(&mut rng);
                let c = l.p(x, y);
                let col = if self.color_adornos == ColorAdornos::Multicolor { rgb(200, 20, 35) } else { self.color_adorno(i) };
                let osc = escalar(col, 0.6);
                let cl = mezclar(col, Color32::WHITE, 0.25);
                let colas = [c + vec2(-s * 0.6, s * 1.4), c + vec2(s * 0.6, s * 1.4)];
                if toon {
                    for p in colas {
                        painter.line_segment([c, p], Stroke::new(s * 0.35 + borde.width * 2.0, tinta));
                    }
                }
                painter.line_segment([c, colas[0]], Stroke::new(s * 0.35, if toon { col } else { osc }));
                painter.line_segment([c, colas[1]], Stroke::new(s * 0.35, col));
                painter.add(Shape::convex_polygon(vec![c, c + vec2(-s, -s * 0.65), c + vec2(-s, s * 0.65)], col, borde));
                if !toon {
                    painter.add(Shape::convex_polygon(vec![c, c + vec2(-s, -s * 0.65), c + vec2(-s * 0.8, -s * 0.1)], cl, Stroke::NONE));
                }
                painter.add(Shape::convex_polygon(vec![c, c + vec2(s, s * 0.65), c + vec2(s, -s * 0.65)], if toon { col } else { osc }, borde));
                painter.circle_filled(c, s * 0.3, escalar(col, 0.8));
                if toon {
                    painter.circle_stroke(c, s * 0.3, borde);
                }
            }
        }

        // Bastones de caramelo
        if self.bastones {
            let mut rng = Rng::new(self.semilla.wrapping_mul(17).wrapping_add(13));
            for _ in 0..7 {
                let (x, y) = punto_en_arbol(&mut rng);
                let r = 0.012;
                let mut pts: Vec<Pos2> = (0..=5).map(|j| l.p(x, y + 0.055 * (1.0 - j as f32 / 5.0))).collect();
                for j in 1..=8 {
                    let ang = PI - PI * j as f32 / 8.0;
                    pts.push(l.p(x + r + r * ang.cos(), y - r * ang.sin()));
                }
                let w = l.s(0.0075);
                if toon {
                    painter.add(Shape::line(pts.clone(), Stroke::new(w + borde.width * 2.0, tinta)));
                } else {
                    painter.add(Shape::line(pts.iter().map(|p| *p + vec2(1.5, 1.5)).collect(), Stroke::new(w, con_alpha(Color32::BLACK, 0.3))));
                }
                for (k, seg) in pts.windows(2).enumerate() {
                    let col = if k % 2 == 0 { rgb(210, 25, 35) } else { rgb(250, 250, 245) };
                    painter.line_segment([seg[0], seg[1]], Stroke::new(w, col));
                }
            }
        }

        // Luces de delante con resplandor
        for &(p, z, fase, i) in luces.iter().filter(|q| q.1 >= 0.0) {
            let (b, col) = self.efecto_luz(i, n, fase, t);
            let vis = 0.55 + 0.45 * z;
            if b > 0.05 {
                if toon {
                    resplandor(painter, p, r * 3.2, col, 0.35 * b * vis);
                } else {
                    resplandor(painter, p, r * 5.0, col, 0.30 * b * vis);
                    resplandor(painter, p, r * 2.2, col, 0.55 * b * vis);
                }
            }
            painter.circle_filled(p, r, escalar(col, 0.3 + 0.7 * b));
            if toon {
                painter.circle_stroke(p, r, Stroke::new(1.2_f32, tinta));
            }
            if b > 0.3 {
                painter.circle_filled(p, r * 0.65, con_alpha(mezclar(col, Color32::WHITE, 0.8), b));
            }
        }

        // Estrella
        if self.estrella {
            let c = l.p(0.5, 0.068);
            let rext = l.s(0.058);
            let rint = rext * 0.42;
            if self.modo_luces != ModoLuces::Apagadas && !toon {
                let pulso = 0.65 + 0.35 * (t * 2.0 * self.velocidad).sin();
                let oro = rgb(255, 225, 120);
                resplandor(painter, c, rext * 2.6, oro, 0.30 * pulso);
                resplandor(painter, c, rext * 1.3, oro, 0.40 * pulso);
                for k in 0..if real { 0 } else { 8 } {
                    let a = k as f32 * PI / 4.0 + t * 0.3;
                    let largo = rext * (1.6 + 0.5 * ((k % 2) as f32));
                    painter.line_segment([c, c + vec2(a.cos(), a.sin()) * largo], Stroke::new(1.0_f32, con_alpha(oro, 0.35 * pulso)));
                }
            }
            let punto = |k: usize, rad: f32| {
                let ang = -PI / 2.0 + k as f32 * PI / 5.0;
                c + vec2(ang.cos() * rad, ang.sin() * rad)
            };
            if toon {
                // estrella plana con contorno grueso y brillo suave
                let pulso = 0.65 + 0.35 * (t * 2.0 * self.velocidad).sin();
                if self.modo_luces != ModoLuces::Apagadas {
                    resplandor(painter, c, rext * 1.8, rgb(255, 225, 120), 0.35 * pulso);
                }
                let contorno: Vec<Pos2> = (0..10).map(|k| punto(k, if k % 2 == 0 { rext } else { rint })).collect();
                painter.add(Shape::closed_line(contorno, Stroke::new(borde.width * 2.0, tinta)));
            }
            if real {
                estrella_real(painter, c, rext, rint, t);
            }
            for k in 0..if real { 0 } else { 10 } {
                let r1 = if k % 2 == 0 { rext } else { rint };
                let r2 = if k % 2 == 0 { rint } else { rext };
                let col = if toon {
                    rgb(255, 210, 40)
                } else if k % 2 == 0 {
                    rgb(255, 222, 80)
                } else {
                    rgb(215, 150, 20)
                };
                painter.add(Shape::convex_polygon(vec![c, punto(k, r1), punto(k + 1, r2)], col, Stroke::NONE));
            }
            if !real {
                painter.circle_filled(c + if toon { vec2(-rint * 0.3, -rint * 0.3) } else { Vec2::ZERO }, rint * 0.4, con_alpha(Color32::WHITE, 0.8));
            }
        }

        // Regalos en 3D
        if self.regalos {
            let cajas = [
                (0.20, 0.835, 0.13, 0.085, rgb(175, 25, 40), rgb(245, 200, 60)),
                (0.63, 0.825, 0.14, 0.095, rgb(35, 75, 175), rgb(240, 240, 245)),
                (0.40, 0.875, 0.11, 0.065, rgb(30, 125, 70), rgb(210, 25, 35)),
            ];
            for (idx, &(x, y, w, h, col, cinta)) in cajas.iter().enumerate() {
                let fondo = l.s(0.025);
                let d = vec2(fondo, -fondo * 0.6);
                let caja = Rect::from_min_max(l.p(x, y), l.p(x + w, y + h));
                if real {
                    regalo_real(painter, caja, d, col, cinta, idx, l.s(0.012));
                    continue;
                }
                painter.add(Shape::convex_polygon(elipse(caja.center_bottom() + vec2(fondo * 0.5, 0.0), caja.width() * 0.6, 3.0), con_alpha(Color32::BLACK, 0.35), Stroke::NONE));
                // cara superior y lateral
                painter.add(Shape::convex_polygon(vec![caja.left_top(), caja.left_top() + d, caja.right_top() + d, caja.right_top()], mezclar(col, Color32::WHITE, 0.2), borde));
                painter.add(Shape::convex_polygon(vec![caja.right_top(), caja.right_top() + d, caja.right_bottom() + d, caja.right_bottom()], escalar(col, 0.6), borde));
                painter.rect(caja, 0.0, col, borde);
                let cw = l.s(0.011);
                painter.rect_filled(Rect::from_center_size(caja.center(), vec2(cw, caja.height())), 0.0, cinta);
                painter.rect_filled(Rect::from_center_size(caja.center(), vec2(caja.width(), cw)), 0.0, escalar(cinta, 0.9));
                let arriba = pos2(caja.center().x, caja.top()) + d * 0.5;
                painter.line_segment([pos2(caja.center().x, caja.top()), arriba], Stroke::new(cw, escalar(cinta, 0.85)));
                painter.circle_stroke(arriba + vec2(-cw, -cw * 0.6), cw * 0.8, Stroke::new(cw * 0.45, cinta));
                painter.circle_stroke(arriba + vec2(cw, -cw * 0.6), cw * 0.8, Stroke::new(cw * 0.45, cinta));
            }
        }

        // Nieve cayendo alrededor del árbol
        if self.nieve_cae {
            let mut rng = Rng::new(999);
            for _ in 0..90 {
                let x0 = rng.f();
                let y0 = rng.f();
                let v = 0.02 + rng.f() * 0.05;
                let tam = 1.0 + rng.f() * 2.0;
                let fase = rng.f() * 2.0 * PI;
                let y = (y0 + t * v).fract();
                let x = x0 + 0.012 * (t * 1.3 + fase).sin();
                let p = pos2(rect.left() + x * rect.width(), rect.top() + y * rect.height());
                painter.circle_filled(p, tam, con_alpha(Color32::WHITE, 0.85));
            }
            if self.nieve_acumula {
                self.dibujar_acumulacion(painter, &l, t);
            }
        }
    }
}

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0] // fondo transparente
    }

    fn auto_save_interval(&self) -> Duration {
        Duration::from_secs(300) // guardar cada 5 min (y al cerrar)
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if self.captura.is_some() {
            return; // el modo captura no toca la configuración del usuario
        }
        // Los campos activos pertenecen al estilo ya aplicado
        let activo = self.estilo_previo.unwrap_or(self.estilo);
        self.decorados[indice(activo)] = Decorado::de(self);
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.recoger_captura(ctx, ViewportId::ROOT);
        self.avanzar_captura(ctx);
        if let Some(c) = self.captura.as_ref().filter(|c| c.panel) {
            let zona = egui::ScrollArea::vertical().vertical_scroll_offset(c.desplazar);
            egui::CentralPanel::default().show(ctx, |ui| {
                zona.show(ui, |ui| self.panel(ui));
            });
            return;
        }
        // Al cambiar de estilo: guardar el decorado del anterior y cargar el del nuevo
        match self.estilo_previo {
            Some(prev) if prev != self.estilo => {
                self.decorados[indice(prev)] = Decorado::de(self);
                self.decorados[indice(self.estilo)].saneado().aplicar(self);
                self.estilo_previo = Some(self.estilo);
            }
            None => self.estilo_previo = Some(self.estilo),
            _ => {}
        }

        // Aplicar tamaño y "siempre encima"
        if (self.tamano - self.tamano_aplicado).abs() > 0.5 {
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(self.tamano * 0.8, self.tamano)));
            self.tamano_aplicado = self.tamano;
        }
        if self.encima_aplicado != Some(self.siempre_encima) {
            let nivel = if self.siempre_encima { WindowLevel::AlwaysOnTop } else { WindowLevel::Normal };
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(nivel));
            self.encima_aplicado = Some(self.siempre_encima);
        }
        if self.cerrar {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let (resp, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());
                let rect = resp.rect;

                // Arrastre manual con la posición global del cursor
                // (sin el rectángulo de Windows y sin tirones)
                let ppp = ctx.input(|i| i.viewport().native_pixels_per_point).unwrap_or(1.0);
                if resp.drag_started_by(egui::PointerButton::Primary) {
                    if let (Some(c), Some(r)) = (cursor_global(), ctx.input(|i| i.viewport().outer_rect)) {
                        self.arrastre = Some(c - r.min.to_vec2() * ppp);
                    }
                }
                if let Some(desfase) = self.arrastre {
                    if ctx.input(|i| i.pointer.primary_down()) {
                        if let Some(c) = cursor_global() {
                            let nueva = (c - desfase.to_vec2()).to_vec2() / ppp;
                            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(nueva.to_pos2()));
                        }
                        ctx.request_repaint(); // refresco completo mientras se mueve
                    } else {
                        self.arrastre = None;
                    }
                }
                if resp.double_clicked() {
                    self.mostrar_opciones = true;
                }

                self.actualizar_cache(rect, ctx);
                let t = ctx.input(|i| i.time) as f32 + if self.captura.is_some() { 85.0 } else { 0.0 };
                self.dibujar(&painter, rect, t);

                if resp.hovered() && !self.mostrar_opciones {
                    let pista = "Arrastra para mover · Clic derecho: menú";
                    let pos = pos2(rect.center().x, rect.bottom() - 6.0);
                    let galley_rect = painter.text(pos, Align2::CENTER_BOTTOM, pista, FontId::proportional(12.0), Color32::TRANSPARENT);
                    painter.rect_filled(galley_rect.expand(4.0), 6.0, con_alpha(Color32::BLACK, 0.6));
                    painter.text(pos, Align2::CENTER_BOTTOM, pista, FontId::proportional(12.0), Color32::WHITE);
                }

                self.menu_abierto = false;
                resp.context_menu(|ui| {
                    self.menu_abierto = true;
                    ui.set_min_width(220.0);
                    if ui.button("⚙   Opciones…").clicked() {
                        self.mostrar_opciones = true;
                        ui.close_menu();
                    }
                    if ui.button("ℹ   Acerca de…").clicked() {
                        self.mostrar_acerca = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    fila_toggle(ui, "📌  Siempre encima", &mut self.siempre_encima);
                    fila_toggle(ui, "🎁  Regalos", &mut self.regalos);
                    fila_toggle(ui, "🎀  Falda del árbol", &mut self.falda);
                    ui.separator();
                    ui.menu_button("🌲   Estilo", |ui| {
                        ui.selectable_value(&mut self.estilo, EstiloArbol::Real, "Real");
                        ui.selectable_value(&mut self.estilo, EstiloArbol::Actual, "Actual");
                        ui.selectable_value(&mut self.estilo, EstiloArbol::Caricatura, "Caricatura");
                    });
                    ui.menu_button("💡   Luces", |ui| {
                        for m in MODOS {
                            ui.selectable_value(&mut self.modo_luces, m, m.nombre());
                        }
                    });
                    ui.separator();
                    if ui.button(egui::RichText::new("✖   Cerrar arbolito").color(ROJO)).clicked() {
                        self.cerrar = true;
                        ui.close_menu();
                    }
                });
            });

        // Ventana de opciones aparte (con marco normal)
        if !self.mostrar_opciones {
            self.pos_opciones = None;
        } else {
            // Al abrirse, colocarla junto al árbol: a la derecha, o a la izquierda si no cabe
            if self.pos_opciones.is_none() {
                let (arbol, pantalla) = ctx.input(|i| (i.viewport().outer_rect, i.viewport().monitor_size));
                if let Some(a) = arbol {
                    let pantalla = pantalla.unwrap_or(vec2(f32::MAX, f32::MAX));
                    let x = if a.max.x + 8.0 + 360.0 <= pantalla.x { a.max.x + 8.0 } else { (a.min.x - 8.0 - 360.0).max(0.0) };
                    let y = a.min.y.min(pantalla.y - 820.0).max(0.0);
                    self.pos_opciones = Some(pos2(x, y));
                }
            }
            let mut constructor = egui::ViewportBuilder::default();
            if let Some(p) = self.pos_opciones {
                constructor = constructor.with_position(p);
            }
            ctx.show_viewport_immediate(
                ViewportId::from_hash_of("opciones"),
                constructor
                    .with_title("Opciones del arbolito")
                    .with_icon(icono())
                    .with_inner_size([360.0, 780.0])
                    .with_always_on_top(),
                |ctx, _clase| {
                    let mut zona = egui::ScrollArea::vertical();
                    if let Some(c) = &self.captura {
                        zona = zona.vertical_scroll_offset(c.desplazar);
                    }
                    egui::CentralPanel::default().show(ctx, |ui| {
                        zona.show(ui, |ui| self.panel(ui));
                    });
                    self.recoger_captura(ctx, ViewportId::from_hash_of("opciones"));
                    if ctx.input(|i| i.viewport().close_requested()) {
                        self.mostrar_opciones = false;
                    }
                },
            );
        }

        // Ventanita "Acerca de", junto al árbol
        if self.mostrar_acerca {
            let mut constructor = egui::ViewportBuilder::default()
                .with_title("Acerca de")
                .with_icon(icono())
                .with_inner_size([300.0, 170.0])
                .with_resizable(false)
                .with_always_on_top();
            if let Some(a) = ctx.input(|i| i.viewport().outer_rect) {
                constructor = constructor.with_position(pos2(a.max.x + 8.0, a.min.y + 40.0));
            }
            ctx.show_viewport_immediate(ViewportId::from_hash_of("acerca"), constructor, |ctx, _clase| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.vertical_centered(acerca_de);
                });
                if ctx.input(|i| i.viewport().close_requested()) {
                    self.mostrar_acerca = false;
                }
            });
        }

        // Repintar solo lo necesario: nada si está minimizado o sin animaciones
        let minimizada = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
        if !minimizada {
            self.actualizar_paso_raton(ctx);
        }
        if self.arrastre.is_none() && !minimizada && self.animado() {
            ctx.request_repaint_after(Duration::from_secs_f32(1.0 / self.fps.clamp(5, 60) as f32));
        }

        // Devolver memoria sin uso a Windows: tras crear el árbol, al minimizar
        // y luego cada 2 minutos (es instantáneo y no afecta a la animación)
        let ahora = ctx.input(|i| i.time);
        if (minimizada && !self.estaba_minimizada) || (self.arrastre.is_none() && ahora >= self.proximo_recorte) {
            sistema::recortar_memoria();
            self.proximo_recorte = ahora + 120.0;
        } else if !self.animado() {
            // sin animaciones no hay fotogramas: despertar para el recorte pendiente
            ctx.request_repaint_after(Duration::from_secs_f64((self.proximo_recorte - ahora).max(0.5)));
        }
        self.estaba_minimizada = minimizada;
    }
}

/// Icono del arbolito para la ventana y la barra de tareas.
fn icono() -> egui::IconData {
    tiny_skia::Pixmap::decode_png(include_bytes!("../assets/arbolito.png"))
        .map(|pm| egui::IconData {
            rgba: pm
                .pixels()
                .iter()
                .flat_map(|p| {
                    let c = p.demultiply();
                    [c.red(), c.green(), c.blue(), c.alpha()]
                })
                .collect(),
            width: pm.width(),
            height: pm.height(),
        })
        .unwrap_or_default()
}

fn main() -> eframe::Result<()> {
    // Solo un arbolito a la vez
    if !sistema::instancia_unica(MUTEX_APP) {
        return Ok(());
    }
    sistema::modo_eficiencia();

    let opciones = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Arbolito navideño")
            .with_icon(icono())
            .with_inner_size([448.0, 560.0])
            .with_decorations(false)
            .with_transparent(true)
            // "Siempre encima" se aplica luego con un comando: ponerlo aquí
            // hacía que la ventana se repintara sin parar (~60 fps).
            .with_resizable(false),
        ..Default::default()
    };
    eframe::run_native(
        "Arbolito navideño",
        opciones,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}

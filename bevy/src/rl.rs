//! Ocupa o lugar da `rust/src/gfx/rl.rs`, com as mesmas funções, mas sem raylib: em vez de desenhar,
//! anota o que o jogo mandou desenhar. Cada quadro anotado vai para o Bevy, em `cena.rs`.
//!
//! É por aqui que as cenas, câmeras, modelos e texturas são os mesmos da amostra C, sem cópia e sem
//! mudar o jogo. O jogo roda em uma linha de execução só dele, e só ela chama estas funções.
#![allow(clippy::too_many_arguments)]

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ffi::{CStr, c_uint, c_void};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, SyncSender};
use std::sync::{Mutex, OnceLock};

/// Um vértice do jogo, já em números comuns.
#[derive(Clone, Copy)]
pub struct Vertex {
    pub at: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub albedo: [f32; 3],
    /// Textura, mais cem vezes o acabamento.
    pub kind: u32,
    pub glow: [f32; 3],
}

pub struct Model {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u16>,
}

#[derive(Clone, Copy)]
pub struct Draw {
    pub mesh: u32,
    pub place: [[f32; 4]; 4],
    pub glow: f32,
}

/// Lugar e alcance, cor e queda, como o jogo manda ao programa dele.
pub type Lamp = [[f32; 4]; 2];

#[derive(Clone, Default)]
pub struct Frame {
    pub draws: Vec<Draw>,
    /// O que só entra nas sombras, por estar fora da imagem.
    pub casting: Vec<Draw>,
    pub lamps: Vec<Lamp>,
    pub eye: [f32; 3],
    pub ahead: [f32; 3],
    /// Lugar e força.
    pub torch: [f32; 4],
    /// Alcance e cosseno da metade do cone.
    pub torch_shape: [f32; 2],
    pub smoke: f32,
    pub time: f32,
    /// O corpo do Daniel, que muda a cada quadro.
    pub living: Option<(u32, Vec<Vertex>)>,
}

/// O que foi para a "memória de vídeo" e o Bevy ainda não pegou.
#[derive(Default)]
pub struct Stock {
    pub models: HashMap<u32, Model>,
    pub sheet: Option<Sheet>,
    /// O brilho de cada textura, da tabela do programa das superfícies.
    pub gloss: Vec<f32>,
}

pub struct Sheet {
    pub side: usize,
    /// Uma imagem quadrada atrás da outra.
    pub pixels: Vec<[u8; 4]>,
}

pub enum Wish {
    /// Desenha e devolve a imagem.
    Picture,
    /// Desenha e grava.
    Photo(PathBuf),
    /// Só desenha: é o que se mede.
    Show,
}

pub struct Link {
    pub ask: SyncSender<(Frame, Wish)>,
    pub answer: Mutex<Receiver<Vec<[u8; 4]>>>,
}

pub static LINK: OnceLock<Link> = OnceLock::new();
pub static STOCK: Mutex<Option<Stock>> = Mutex::new(None);

fn stock<T>(change: impl FnOnce(&mut Stock) -> T) -> T {
    let mut held = STOCK.lock().expect("ninguém falha com o estoque na mão");
    change(held.get_or_insert_default())
}

fn send(frame: Frame, wish: Wish) -> Vec<[u8; 4]> {
    let link = LINK.get().expect("o Bevy abre antes do jogo");
    if link.ask.send((frame, wish)).is_err() {
        // A janela fechou: o jogo não tem mais para quem desenhar.
        std::process::exit(0);
    }
    link.answer.lock().expect("só o jogo espera").recv().unwrap_or_else(|_| std::process::exit(0))
}

#[derive(Default)]
struct Recorder {
    last_id: u32,
    /// Programa e nome de cada uniforme.
    slots: Vec<(u32, String)>,
    values: Vec<Vec<[f32; 4]>>,
    surface: u32,
    program: u32,
    is_mirror: bool,
    /// Buffer que muda e a malha dele.
    living: Option<(u32, u32)>,
    known: HashSet<[u32; 8]>,
    frame: Frame,
}

impl Recorder {
    fn id(&mut self) -> u32 {
        self.last_id += 1;
        self.last_id
    }

    /// O valor de um uniforme do programa em uso.
    fn value(&self, name: &str) -> &[[f32; 4]] {
        let slot = self.slots.iter().position(|(program, n)| *program == self.program && n == name);
        slot.map_or(&[], |slot| &self.values[slot])
    }

    fn one(&self, name: &str) -> [f32; 4] {
        self.value(name).first().copied().unwrap_or_default()
    }

    fn draw(&mut self, mesh: u32) {
        if self.is_mirror {
            return;
        }
        let mut place = [[0.0; 4]; 4];
        place.iter_mut().zip(self.value("u_model")).for_each(|(to, from)| *to = *from);
        let draw = Draw { mesh, place, glow: self.one("u_glow")[0] };
        if self.program != self.surface {
            self.frame.casting.push(draw);
            return;
        }
        let count = self.one("u_light_count")[0] as usize;
        let lamps: Vec<Lamp> = self
            .value("u_light_at")
            .iter()
            .zip(self.value("u_light_color"))
            .take(count)
            .map(|(at, color)| [*at, *color])
            .collect();
        for lamp in lamps {
            if self.known.insert(std::array::from_fn(|i| lamp[i / 4][i % 4].to_bits())) {
                self.frame.lamps.push(lamp)
            }
        }
        let first3 = |v: [f32; 4]| [v[0], v[1], v[2]];
        let torch = self.one("u_torch_at");
        if self.frame.draws.is_empty() {
            self.frame.eye = first3(self.one("u_eye"));
            self.frame.ahead = first3(self.one("u_torch_axis"));
            self.frame.torch = torch;
            let shape = self.one("u_torch_shape");
            self.frame.torch_shape = [shape[0], shape[1]];
            self.frame.smoke = self.one("u_smoke")[0]
        }
        self.frame.draws.push(draw)
    }

    /// O quadro pronto. Do que as luzes viram, fica só o que a imagem não tem: o resto é o mesmo objeto.
    fn take(&mut self) -> Frame {
        let mut frame = std::mem::take(&mut self.frame);
        self.known.clear();
        let bits = |d: &Draw| d.place.as_flattened().iter().map(|n| n.to_bits()).collect::<Vec<u32>>();
        let home = |d: &Draw| d.place[3] == [0.0, 0.0, 0.0, 1.0];
        let mut places: HashSet<(Vec<u32>, u32)> = HashSet::new();
        // Os pedaços do andar estão todos na origem: só a malha diz qual é.
        let key = |d: &Draw| (bits(d), if home(d) { d.mesh } else { 0 });
        places.extend(frame.draws.iter().map(key));
        frame.casting.retain(|d| places.insert(key(d)));
        frame
    }
}

thread_local! {
    static NOTES: RefCell<Recorder> = RefCell::default();
}

fn note<T>(change: impl FnOnce(&mut Recorder) -> T) -> T {
    NOTES.with_borrow_mut(change)
}

#[derive(Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

#[derive(Clone, Copy)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Copy)]
pub struct Texture {
    pub id: u32,
    pub width: i32,
    pub height: i32,
}

#[derive(Clone, Copy)]
pub struct RenderTexture {
    pub id: u32,
    pub texture: Texture,
}

/// O que não tem efeito aqui: o Bevy cuida do estado da placa sozinho.
macro_rules! nothing {
    ($($name:ident($($arg:ident: $kind:ty),*);)*) => {
        $(pub fn $name($(_: $kind),*) {})*
    };
}

nothing! {
    close_window();
    begin_drawing();
    enable_cursor();
    disable_cursor();
    toggle_borderless();
    clear(color: Color);
    rectangle(x: i32, y: i32, width: i32, height: i32, color: Color);
    begin_texture(target: RenderTexture);
    end_texture();
    flush();
    enable_depth_test();
    disable_depth_test();
    enable_depth_mask();
    disable_depth_mask();
    enable_blend();
    disable_blend();
    disable_program();
    texture_slot(slot: i32);
    enable_texture(id: u32);
    disable_texture();
    disable_vertex_array();
    enable_framebuffer(id: u32);
    disable_framebuffer();
    viewport(x: i32, y: i32, width: i32, height: i32);
    clear_buffers();
    scale_drawing(x: f32, y: f32, z: f32);
    follow_monitor();
    copy_to_window(from: RenderTexture, at: (i32, i32), width: i32, height: i32);
    draw_warped(texture: Texture, uv: [(f32, f32); 4], at: [(f32, f32); 4], tint: Color);
    draw_texture(texture: Texture, from: Rect, to: Rect, tint: Color);
    set_uniform_int(slot: i32, value: i32);
    draw_placed(vertices: i32);
    draw_triangle();
    close_sound();
    return_memory();
}

pub fn should_close() -> bool {
    false
}

pub fn is_focused() -> bool {
    true
}

pub fn is_minimized() -> bool {
    false
}

pub fn is_key_down(_: i32) -> bool {
    false
}

pub fn is_button_down(_: i32) -> bool {
    false
}

pub fn screen_width() -> i32 {
    960
}

pub fn screen_height() -> i32 {
    720
}

pub fn is_framebuffer_complete(_: u32) -> bool {
    true
}

pub fn was_uncovered() -> bool {
    false
}

pub fn mouse() -> ((f32, f32), (f32, f32)) {
    ((0.0, 0.0), (0.0, 0.0))
}

/// Sem placa de som: o jogo sabe continuar mudo.
pub fn open_sound(_: u32, _: extern "C" fn(*mut c_void, c_uint)) -> bool {
    false
}

#[derive(Clone, Copy, Default)]
pub struct Presses {
    pub click: bool,
}

impl Presses {
    pub fn keys(&self) -> impl Iterator<Item = i32> {
        std::iter::empty()
    }

    pub fn letters(&self) -> impl Iterator<Item = char> {
        std::iter::empty()
    }

    pub fn has(&self, _: &[i32]) -> bool {
        false
    }
}

pub fn poll_input() -> Presses {
    Presses::default()
}

pub fn enable_program(id: u32) {
    note(|n| n.program = id)
}

pub fn render_texture(width: i32, height: i32) -> RenderTexture {
    let id = note(Recorder::id);
    RenderTexture { id, texture: Texture { id, width, height } }
}

pub fn render_texture_with_depth(width: i32, height: i32) -> (RenderTexture, u32, RenderTexture) {
    let target = render_texture(width, height);
    (target, note(Recorder::id), target)
}

pub fn depth_target(_: i32) -> (u32, u32) {
    note(|n| (n.id(), n.id()))
}

pub fn program(_: &CStr, fragment: &CStr) -> Option<u32> {
    let id = note(Recorder::id);
    let text = fragment.to_string_lossy();
    // Só o programa das superfícies tem a tabela do brilho.
    if let Some((_, table)) = text.split_once("const float GLOSS[")
        && let Some((_, table)) = table.split_once("float[](")
        && let Some((table, _)) = table.split_once(')')
    {
        let gloss = table.split(',').filter_map(|n| n.trim().parse().ok()).collect();
        stock(|s| s.gloss = gloss);
        note(|n| n.surface = id)
    }
    Some(id)
}

pub fn uniform(program: u32, name: &CStr) -> i32 {
    let name = name.to_string_lossy();
    note(|n| {
        if let Some(slot) = n.slots.iter().position(|(p, known)| *p == program && *known == name) {
            return slot as i32;
        }
        n.slots.push((program, name.into_owned()));
        n.values.push(Vec::new());
        n.slots.len() as i32 - 1
    })
}

pub fn set_uniform<const N: usize>(slot: i32, values: &[[f32; N]]) {
    note(|n| {
        let Some(kept) = n.values.get_mut(slot as usize) else { return };
        kept.clear();
        kept.extend(values.iter().map(|v| std::array::from_fn(|i| if i < N { v[i] } else { 0.0 })));
        if n.slots[slot as usize].1 == "u_time" {
            n.frame.time = values[0][0]
        }
    })
}

#[derive(Clone, Copy)]
pub struct GpuMesh {
    array: u32,
}

#[derive(Clone, Copy)]
pub enum Part {
    Floats(#[allow(dead_code)] i32),
    Halves(#[allow(dead_code)] i32),
    Bytes(#[allow(dead_code)] i32),
}

fn from_half(bits: u16) -> f32 {
    let (exponent, rest) = (i32::from(bits >> 10 & 31), f32::from(bits & 1023));
    if exponent == 0 { rest * 2.0_f32.powi(-24) } else { (1.0 + rest / 1024.0) * 2.0_f32.powi(exponent - 15) }
}

/// Os 40 bytes de `PackedVertex`: lugar, normal, uv, cor com a textura, e brilho.
fn unpacked<V: Copy>(vertices: &[V]) -> Vec<Vertex> {
    assert_eq!(size_of::<V>(), 40, "o vértice do jogo mudou");
    // SAFETY: `PackedVertex` é `repr(C)`, sem buracos: 40 bytes de números.
    let bytes = unsafe { std::slice::from_raw_parts(vertices.as_ptr().cast::<u8>(), size_of_val(vertices)) };
    let (each, _) = bytes.as_chunks::<40>();
    each.iter()
        .map(|b| {
            let float = |i: usize| f32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
            let half = |i: usize| from_half(u16::from_le_bytes([b[i], b[i + 1]]));
            let slope = |i: usize| f32::from(b[i] as i8) / 127.0;
            Vertex {
                at: [float(0), float(4), float(8)],
                normal: [slope(12), slope(13), slope(14)],
                uv: [float(16), float(20)],
                albedo: [half(24), half(26), half(28)],
                kind: half(30).round() as u32,
                glow: [half(32), half(34), half(36)],
            }
        })
        .collect()
}

pub fn upload<V: Copy>(vertices: &[V], indices: &[u16], _: &[Part]) -> GpuMesh {
    let array = note(Recorder::id);
    stock(|s| s.models.insert(array, Model { vertices: unpacked(vertices), indices: indices.to_vec() }));
    GpuMesh { array }
}

pub fn upload_living<V: Copy>(vertices: &[V], indices: &[u16], parts: &[Part]) -> (GpuMesh, u32) {
    let mesh = upload(vertices, indices, parts);
    let buffer = note(|n| {
        let buffer = n.id();
        n.living = Some((buffer, mesh.array));
        buffer
    });
    (mesh, buffer)
}

pub fn change_vertices<V: Copy>(buffer: u32, vertices: &[V]) {
    note(|n| {
        if let Some((_, mesh)) = n.living.filter(|(known, _)| *known == buffer) {
            n.frame.living = Some((mesh, unpacked(vertices)))
        }
    })
}

pub fn draw_mesh(mesh: GpuMesh) {
    note(|n| n.draw(mesh.array))
}

pub fn finish() {
    note(|n| drop(n.take()))
}

pub fn show() {
    let frame = note(Recorder::take);
    if !frame.draws.is_empty() {
        send(frame, Wish::Show);
    }
}

/// Uma figura lida de um PNG, ou o quadro que o Bevy vai desenhar quando alguém pedir os pixels.
pub struct Image {
    width: usize,
    pixels: OnceLock<Vec<[u8; 4]>>,
    frame: Mutex<Option<Frame>>,
}

impl Image {
    pub fn from_png(file: &[u8]) -> Option<Image> {
        let (width, pixels) = crate::cena::read_png(file)?;
        Some(Image { width, pixels: OnceLock::from(pixels), frame: Mutex::new(None) })
    }

    pub fn from_render(target: RenderTexture) -> Option<Image> {
        let frame = note(Recorder::take);
        Some(Image { width: target.texture.width as usize, pixels: OnceLock::new(), frame: Mutex::new(Some(frame)) })
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.pixels().len() / self.width
    }

    fn wanted(&self) -> Frame {
        self.frame.lock().ok().and_then(|mut f| f.take()).unwrap_or_default()
    }

    pub fn pixels(&self) -> &[[u8; 4]] {
        self.pixels.get_or_init(|| send(self.wanted(), Wish::Picture))
    }

    pub fn texture(&self) -> Texture {
        Texture { id: note(Recorder::id), width: self.width as i32, height: self.height() as i32 }
    }

    pub fn save(&self, path: &Path) -> bool {
        !send(self.wanted(), Wish::Photo(path.to_path_buf())).is_empty()
    }
}

pub fn save_pixels(_: &mut [[u8; 4]], _: usize, _: &Path) -> bool {
    false
}

pub fn texture_from(pixels: &mut [[u8; 4]], width: usize) -> Texture {
    Texture { id: note(Recorder::id), width: width as i32, height: (pixels.len() / width) as i32 }
}

/// As funções do OpenGL que `rust/src/sample/gl.rs` pega da raylib pelo nome.
mod opengl {
    #![allow(non_upper_case_globals)]
    use super::*;

    type Image3 = unsafe extern "system" fn(u32, i32, i32, i32, i32, i32, i32, u32, u32, *const c_void);

    #[unsafe(no_mangle)]
    static glad_glBindTexture: Option<extern "system" fn(u32, u32)> = Some(two);
    #[unsafe(no_mangle)]
    static glad_glGenTextures: Option<unsafe extern "system" fn(i32, *mut u32)> = Some(generate);
    #[unsafe(no_mangle)]
    static glad_glTexImage3D: Option<Image3> = Some(layers);
    #[unsafe(no_mangle)]
    static glad_glTexParameteri: Option<extern "system" fn(u32, u32, i32)> = Some(set);
    #[unsafe(no_mangle)]
    static glad_glGenerateMipmap: Option<extern "system" fn(u32)> = Some(one);
    #[unsafe(no_mangle)]
    static glad_glFrontFace: Option<extern "system" fn(u32)> = Some(front);

    extern "system" fn two(_: u32, _: u32) {}
    extern "system" fn set(_: u32, _: u32, _: i32) {}
    extern "system" fn one(_: u32) {}

    unsafe extern "system" fn generate(_: i32, out: *mut u32) {
        // SAFETY: o jogo pede uma de cada vez, com lugar para ela.
        unsafe { *out = note(Recorder::id) }
    }

    unsafe extern "system" fn layers(
        _: u32,
        _: i32,
        _: i32,
        width: i32,
        height: i32,
        count: i32,
        _: i32,
        _: u32,
        kind: u32,
        pixels: *const c_void,
    ) {
        assert_eq!(kind, 0x1401, "só a amostra C, com quatro bytes por pixel");
        let long = (width * height * count) as usize;
        // SAFETY: `gl::layers` conferiu que há exatamente estes pixels.
        let pixels = unsafe { std::slice::from_raw_parts(pixels.cast::<[u8; 4]>(), long) }.to_vec();
        stock(|s| s.sheet = Some(Sheet { side: width as usize, pixels }))
    }

    /// Enquanto as faces estão viradas, o jogo desenha o espelho do piso.
    extern "system" fn front(way: u32) {
        note(|n| n.is_mirror = way == 0x0900)
    }
}

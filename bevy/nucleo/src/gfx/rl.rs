//! Ocupa o lugar de `rust/src/gfx/rl.rs`, com as poucas funções dela que as telas do jogo usam, mas sem
//! raylib: o que se manda desenhar em duas dimensões fica anotado em folhas, para quem tiver a placa de vídeo.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::path::Path;
use std::sync::Mutex;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Texture {
    pub id: u32,
    pub width: i32,
    pub height: i32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct RenderTexture {
    pub id: u32,
    pub texture: Texture,
}

/// Só para `packed.rs`, que diz do que é feito um vértice.
#[derive(Clone, Copy)]
pub enum Part {
    Floats(i32),
    Halves(i32),
    Bytes(i32),
}

/// O que cobre um retângulo anotado.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cover {
    Plain,
    /// Uma letra: `from` é o lugar dela na figura da fonte.
    Letter,
    /// Uma figura inteira, ou parte dela, em pixels.
    Picture(u32),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mark {
    pub cover: Cover,
    pub from: Rect,
    pub to: Rect,
    pub color: Color,
}

/// A folha da tela. As outras têm o número da textura em que seriam pintadas.
pub const SCREEN_PAGE: u32 = 0;

#[derive(Default)]
struct Notebook {
    last_id: u32,
    page: u32,
    pages: HashMap<u32, Vec<Mark>>,
    /// A última imagem pronta, para as fotos.
    picture: Option<(Vec<[u8; 4]>, usize)>,
}

thread_local! {
    static NOTEBOOK: RefCell<Notebook> = RefCell::default();
}

fn note<T>(change: impl FnOnce(&mut Notebook) -> T) -> T {
    NOTEBOOK.with_borrow_mut(change)
}

fn new_id() -> u32 {
    note(|n| {
        n.last_id += 1;
        n.last_id
    })
}

pub fn mark(mark: Mark) {
    note(|n| n.pages.entry(n.page).or_default().push(mark))
}

/// O que foi anotado em uma folha, que fica em branco.
pub fn take_page(page: u32) -> Vec<Mark> {
    note(|n| n.pages.remove(&page)).unwrap_or_default()
}

pub fn begin_texture(target: RenderTexture) {
    note(|n| {
        n.page = target.id;
        n.pages.remove(&target.id);
    })
}

pub fn end_texture() {
    note(|n| n.page = SCREEN_PAGE)
}

pub fn render_texture(width: i32, height: i32) -> RenderTexture {
    let id = new_id();
    RenderTexture { id, texture: Texture { id, width, height } }
}

pub fn draw_texture(texture: Texture, from: Rect, to: Rect, tint: Color) {
    mark(Mark { cover: Cover::Picture(texture.id), from, to, color: tint })
}

/// A tela do celular em movimento: no Bevy ela é uma face do aparelho, em três dimensões.
pub fn draw_warped(_: Texture, _: [(f32, f32); 4], _: [(f32, f32); 4], _: Color) {}

/// A figura única da raylib simples, que aqui ninguém usa: as texturas saem de `sample::Sheet`.
pub fn texture_from(pixels: &mut [[u8; 4]], width: usize) -> Texture {
    Texture { id: new_id(), width: width as i32, height: (pixels.len() / width) as i32 }
}

/// Uma figura em memória.
pub struct Image {
    width: usize,
    pixels: Vec<[u8; 4]>,
}

impl Image {
    /// `None` se não for um PNG de oito bits por cor.
    pub fn from_png(file: &[u8]) -> Option<Image> {
        let mut decoder = png::Decoder::new(std::io::Cursor::new(file));
        decoder.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
        let mut reader = decoder.read_info().ok()?;
        let mut data = vec![0; reader.output_buffer_size()?];
        let info = reader.next_frame(&mut data).ok()?;
        let data = &data[..info.buffer_size()];
        let pixels = match info.color_type {
            png::ColorType::Rgba => data.as_chunks::<4>().0.to_vec(),
            png::ColorType::GrayscaleAlpha => data.as_chunks::<2>().0.iter().map(|[g, a]| [*g, *g, *g, *a]).collect(),
            _ => return None,
        };
        Some(Image { width: info.width as usize, pixels })
    }

    /// A última imagem que o motor entregou por `set_picture`.
    pub fn from_render(_: RenderTexture) -> Option<Image> {
        note(|n| n.picture.take()).map(|(pixels, width)| Image { width, pixels })
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.pixels.len() / self.width
    }

    pub fn pixels(&self) -> &[[u8; 4]] {
        &self.pixels
    }

    pub fn save(&self, path: &Path) -> bool {
        let Ok(file) = std::fs::File::create(path) else { return false };
        let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), self.width as u32, self.height() as u32);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
        let solid: Vec<u8> = self.pixels.iter().flat_map(|[r, g, b, _]| [*r, *g, *b]).collect();
        encoder.write_header().and_then(|mut w| w.write_image_data(&solid)).is_ok()
    }
}

/// Entrega a imagem pronta a quem tira as fotos.
pub fn set_picture(pixels: Vec<[u8; 4]>, width: usize) {
    note(|n| n.picture = Some((pixels, width)))
}

/// Enche o som pedido pela placa: tantos pares de amostras de 16 bits.
pub type Feed = extern "C" fn(*mut c_void, u32);
/// Abre a placa na frequência pedida, ou diz que não dá.
pub type Opener = fn(u32, Feed) -> bool;

static SOUND_CARD: Mutex<Option<Opener>> = Mutex::new(None);

/// Sem isto antes de `Audio::new`, o jogo fica mudo.
pub fn set_sound_card(open: Opener) {
    *SOUND_CARD.lock().unwrap_or_else(|held| held.into_inner()) = Some(open)
}

pub fn open_sound(rate: u32, feed: Feed) -> bool {
    let open = *SOUND_CARD.lock().unwrap_or_else(|held| held.into_inner());
    open.is_some_and(|open| open(rate, feed))
}

/// Quem abriu a placa a fecha ao sair.
pub fn close_sound() {}

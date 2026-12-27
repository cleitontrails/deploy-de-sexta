//! Os gestos do Leo por cima dos passos: tirar o celular para iluminar ou para ler, e beber o café. Cada gesto
//! mexe só no braço (e, às vezes, na cabeça): os ossos são separados em grupos, e as animações de andar deixam de
//! mandar no grupo que o gesto usa. O celular e a caneca vêm presos às mãos no `leo.glb` e só aparecem no gesto.

use bevy::animation::graph::AnimationMask;
use bevy::prelude::*;
use nucleo::prelude as jogo;

const RIGHT_ARM: u32 = 0;
const LEFT_ARM: u32 = 1;
const HEAD: u32 = 2;
/// O tronco, o quadril e as pernas.
const REST: u32 = 3;
const ALL: AnimationMask = 0b1111;

/// Cada animação de gesto e os grupos em que ela mexe.
pub const CLIPS: [(&str, AnimationMask); 3] =
    [("iluminar", 1 << RIGHT_ARM), ("ler", 1 << RIGHT_ARM | 1 << HEAD), ("beber", 1 << LEFT_ARM | 1 << HEAD)];

/// Os nomes das coisas na mão, no arquivo: o celular e a caneca.
pub const PROPS: [&str; 2] = ["celular", "caneca"];
/// O ponto do arquivo de onde sai o facho: a lâmpada do celular.
pub const LAMP: &str = "facho";

/// De onde sai o facho desenhado. As regras de alcance e de visão continuam partindo dos olhos.
#[derive(Resource, Default)]
pub struct Lamp {
    pub from: Option<Entity>,
    /// De 0, dos olhos como sempre, a 1, da mão: o braço da lanterna sobe e o facho vai junto.
    pub weight: f32,
}

/// Segundos para o braço subir com a lanterna, e para descer.
const AIM_LIGHT: f32 = 0.4;
const LOWER_LIGHT: f32 = 0.3;

/// O grupo de um osso do esqueleto `game_engine`.
pub fn group_of(bone: &str) -> u32 {
    const ARM: [&str; 9] = ["clavicle", "upperarm", "lowerarm", "hand", "index", "middle", "ring", "pinky", "thumb"];
    let is_arm = ARM.iter().any(|part| bone.starts_with(part));
    match () {
        () if is_arm && bone.ends_with("_r") => RIGHT_ARM,
        () if is_arm && bone.ends_with("_l") => LEFT_ARM,
        () if bone == "neck_01" || bone == "head" => HEAD,
        () => REST,
    }
}

/// A máscara do nó de um gesto: tudo menos o que ele mexe.
pub fn mask_of(groups: AnimationMask) -> AnimationMask {
    ALL & !groups
}

/// Quanto o braço da lanterna já subiu, de 0 a 1.
#[derive(Default, Clone, Copy)]
pub struct Arms {
    light: f32,
}

/// O que as mãos fazem agora.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Hands {
    /// Para cada um de `CLIPS`: em que ponto, de 0 a 1, e com que peso.
    pub play: [Option<(f32, f32)>; 3],
    pub phone: bool,
    pub cup: bool,
}

impl Hands {
    /// Os grupos que os passos têm de largar.
    pub fn taken(&self) -> AnimationMask {
        CLIPS.iter().zip(self.play).filter(|(_, play)| play.is_some()).fold(0, |mask, ((_, groups), _)| mask | groups)
    }
}

impl Arms {
    /// Um quadro. `instant` é para as fotos, que não esperam o braço subir.
    pub fn step(&mut self, o: &jogo::Office, delta: f32, instant: bool) -> Hands {
        let p = &o.player;
        // Agarrado, mirando ou com a mochila aberta, as mãos são de outra coisa.
        let free = o.grabbed_left <= 0.0 && !p.aiming && !o.showdown.holds_gun() && !o.pack.is_open;
        let hidden = p.spot.is_some() || p.passage.is_some();
        // Guardando o aparelho para reacender a lanterna, o braço vai direto para ela, sem passar pelo bolso.
        let coming_back = !p.handset.is_out && p.handset.relight && p.handset.raise > 0.0;
        let lit = free && !hidden && (p.battery.is_on || coming_back);
        let step = if instant {
            1.0
        } else if lit {
            delta / AIM_LIGHT
        } else {
            delta / LOWER_LIGHT
        };
        self.light = if lit { (self.light + step).min(1.0) } else { (self.light - step).max(0.0) };
        let raise = if free { p.handset.raise } else { 0.0 };
        // Entre a lanterna e a leitura, as duas poses se misturam.
        let reading = if raise > 0.0 { raise / (raise + self.light) } else { 0.0 };
        let drunk = (free && o.pack.drinking > 0.0).then_some(1.0 - o.pack.drinking / jogo::DRINK_SECONDS);
        Hands {
            play: [
                (self.light > 0.0).then_some((self.light, 1.0 - reading)),
                (raise > 0.0).then_some((raise, reading)),
                drunk.map(|at| (at, 1.0)),
            ],
            // Só depois que a mão sai do bolso.
            phone: raise > 0.2 || self.light > 0.25,
            cup: drunk.is_some(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gesture_takes_only_its_arm_from_the_steps() {
        assert_eq!(group_of("thumb_03_r"), RIGHT_ARM);
        assert_eq!(group_of("clavicle_l"), LEFT_ARM);
        assert_eq!(group_of("head"), HEAD);
        assert!(["spine_03", "thigh_r", "ball_l", "pelvis"].into_iter().all(|bone| group_of(bone) == REST));
        let drinking = Hands { play: [None, None, Some((0.5, 1.0))], ..Hands::default() };
        assert_eq!(drinking.taken(), 1 << LEFT_ARM | 1 << HEAD);
        assert_eq!(drinking.taken() & mask_of(CLIPS[2].1), 0);
        assert_eq!(Hands::default().taken(), 0)
    }
}

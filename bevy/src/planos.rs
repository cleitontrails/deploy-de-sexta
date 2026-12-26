//! Os planos encenados, à moda do Silent Hill 3: em certas áreas do andar a câmera fica num canto e só gira
//! atrás de quem joga. Aqui está só a escolha: que plano vale e quanto dele já entrou. Quem desenha é
//! `terceira.rs`.

use nucleo::prelude as jogo;

/// Um plano: onde vale e de onde se olha.
#[derive(Clone, Copy)]
pub struct Shot {
    /// Só os testes dizem o nome.
    #[cfg_attr(not(test), allow(dead_code))]
    pub name: &'static str,
    pub area: jogo::Area,
    /// Onde a câmera fica; `y` é a altura.
    pub eye: jogo::Vec3,
}

const fn shot(name: &'static str, (x, z, width, depth): (f32, f32, f32, f32), eye: (f32, f32, f32)) -> Shot {
    Shot { name, area: jogo::Area { x, z, width, depth }, eye: jogo::Vec3 { x: eye.0, y: eye.1, z: eye.2 } }
}

/// A tabela: área (canto, largura e fundo, como em `ZONES`) e câmera (x, altura, z). O teto está a 2,7.
pub const SHOTS: [Shot; 6] = [
    shot("entrada", (-15.0, -58.5, 21.0, 10.5), (-4.0, 2.55, -49.0)),
    // Só um trecho dele: inteiro, são 95 m, e a névoa fecha antes dos 15.
    shot("corredor principal", (6.0, -24.0, 3.0, 12.0), (8.3, 2.55, -10.6)),
    shot("sala de vidro", (-4.0, -77.0, 10.0, 9.0), (-3.5, 2.5, -68.5)),
    shot("sala de reunião", (-32.0, -81.5, 15.0, 13.5), (-21.5, 2.55, -68.6)),
    shot("banheiro feminino", (9.0, -16.0, 7.0, 8.0), (15.5, 2.5, -8.5)),
    shot("banheiro masculino", (9.0, -8.0, 7.0, 8.0), (15.5, 2.5, -0.5)),
];

/// O que a câmera encenada não atravessa: o que tapa a vista e também o vidro.
pub const WALLS: u32 = jogo::BLOCKS_SIGHT | jogo::BLOCKS_BODY;

/// Para entrar é preciso passar tanto da borda para dentro, e para sair, tanto para fora.
pub const ENTER_MARGIN: f32 = 0.6;
pub const LEAVE_MARGIN: f32 = 0.3;
/// Daniel mais perto do que isto, mesmo atrás de uma parede, é alarme. Ele só acaba além de `FAR`.
pub const NEAR: f32 = 14.0;
pub const FAR: f32 = 17.0;
/// E depois de tanto tempo assim, sem interrupção: trocar a cada passo seria pior do que não trocar.
pub const CALM_SECONDS: f32 = 4.0;
/// Quanto leva para o plano entrar, para sair e para sair no susto.
pub const ENTER_SECONDS: f32 = 1.0;
pub const LEAVE_SECONDS: f32 = 0.8;
pub const ALARM_SECONDS: f32 = 0.2;

/// O que se sabe de Daniel. Sem ele no andar, tudo vazio.
#[derive(Clone, Copy, Default)]
pub struct Threat {
    /// No chão.
    pub distance: Option<f32>,
    pub seen: bool,
    pub chasing: bool,
}

#[derive(Default)]
pub struct Cut {
    /// A área em que quem joga entrou.
    area: Option<usize>,
    /// A área cujo plano a tecla de recentrar dispensou.
    dismissed: Option<usize>,
    /// Segundos de sossego que ainda faltam. Zero: não há alarme.
    calm_left: f32,
    showing: Option<usize>,
    weight: f32,
}

fn holds(area: jogo::Area, at: jogo::Vec3, grown: f32) -> bool {
    at.x > area.x - grown && at.x < area.x + area.width + grown && at.z > area.z - grown && at.z < area.z + area.depth + grown
}

impl Cut {
    pub fn step(&mut self, at: jogo::Vec3, threat: Threat, recentre: bool, delta: f32) {
        if self.area.is_some_and(|i| !holds(SHOTS[i].area, at, LEAVE_MARGIN)) {
            (self.area, self.dismissed) = (None, None)
        }
        if self.area.is_none() {
            self.area = SHOTS.iter().position(|s| holds(s.area, at, -ENTER_MARGIN))
        }
        if recentre {
            self.dismissed = self.area
        }
        let within = |range: f32| threat.distance.is_some_and(|d| d < range);
        if threat.seen || threat.chasing || within(NEAR) {
            self.calm_left = CALM_SECONDS
        } else if !within(FAR) {
            self.calm_left = (self.calm_left - delta).max(0.0)
        } else if self.calm_left > 0.0 {
            self.calm_left = CALM_SECONDS
        }
        let alarmed = self.calm_left > 0.0;
        let wanted = self.area.filter(|_| !alarmed && self.area != self.dismissed);
        if self.weight == 0.0 {
            self.showing = wanted
        }
        // De um plano a outro, passa pela câmera que segue.
        self.weight = if wanted.is_some() && wanted == self.showing {
            (self.weight + delta / ENTER_SECONDS).min(1.0)
        } else {
            let lasts = if alarmed { ALARM_SECONDS } else { LEAVE_SECONDS };
            (self.weight - delta / lasts).max(0.0)
        }
    }

    /// A câmera deixou de ser de terceira pessoa: o plano volta a entrar do começo. O alarme continua.
    pub fn rest(&mut self) {
        self.weight = 0.0
    }

    /// Qual plano está na tela, ainda que só em parte.
    pub fn shot(&self) -> Option<usize> {
        self.showing
    }

    /// De 0, a câmera que segue, a 1, o plano; devagar no começo e no fim.
    pub fn blend(&self) -> f32 {
        if self.showing.is_none() {
            return 0.0;
        }
        self.weight * self.weight * (3.0 - 2.0 * self.weight)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 1.0 / 60.0;

    fn calm() -> Threat {
        Threat::default()
    }

    fn run(cut: &mut Cut, at: jogo::Vec3, threat: Threat, seconds: f32) {
        for _ in 0..(seconds / STEP).ceil() as usize {
            cut.step(at, threat, false, STEP)
        }
    }

    fn middle(shot: usize) -> jogo::Vec3 {
        let a = SHOTS[shot].area;
        jogo::v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5)
    }

    /// Um pouco para dentro (ou, negativo, para fora) da borda oeste.
    fn by_the_edge(shot: usize, inside: f32) -> jogo::Vec3 {
        jogo::v3(SHOTS[shot].area.x + inside, 0.0, middle(shot).z)
    }

    fn near() -> Threat {
        Threat { distance: Some(NEAR - 1.0), ..calm() }
    }

    #[test]
    fn each_area_has_its_shot_and_it_comes_in_smoothly() {
        for (shot, its) in SHOTS.iter().enumerate() {
            let mut cut = Cut::default();
            cut.step(middle(shot), calm(), false, STEP);
            cut.step(middle(shot), calm(), false, STEP);
            assert_eq!(cut.shot(), Some(shot), "{}", its.name);
            assert!(cut.blend() < 0.1, "sem corte seco");
            run(&mut cut, middle(shot), calm(), ENTER_SECONDS);
            assert_eq!(cut.blend(), 1.0)
        }
    }

    #[test]
    fn outside_of_every_area_the_camera_follows() {
        let mut cut = Cut::default();
        run(&mut cut, jogo::v3(-3.0, 0.0, -27.0), calm(), 2.0);
        assert_eq!(cut.blend(), 0.0)
    }

    #[test]
    fn the_edge_is_not_enough_to_enter_and_stepping_back_to_it_does_not_leave() {
        let mut cut = Cut::default();
        run(&mut cut, by_the_edge(0, ENTER_MARGIN * 0.5), calm(), 2.0);
        assert_eq!(cut.blend(), 0.0);
        run(&mut cut, middle(0), calm(), 2.0);
        for inside in [0.1, -LEAVE_MARGIN * 0.5, 0.2, -LEAVE_MARGIN * 0.5] {
            run(&mut cut, by_the_edge(0, inside), calm(), 0.3);
            assert_eq!((cut.shot(), cut.blend()), (Some(0), 1.0), "{inside}")
        }
        run(&mut cut, by_the_edge(0, -LEAVE_MARGIN - 0.1), calm(), 2.0);
        assert_eq!(cut.blend(), 0.0)
    }

    #[test]
    fn daniel_near_seen_or_chasing_brings_the_following_camera_back_at_once() {
        let seen = Threat { distance: Some(25.0), seen: true, ..calm() };
        let chasing = Threat { distance: Some(40.0), chasing: true, ..calm() };
        for threat in [near(), seen, chasing] {
            let mut cut = Cut::default();
            run(&mut cut, middle(0), calm(), 2.0);
            run(&mut cut, middle(0), threat, ALARM_SECONDS + STEP);
            assert_eq!(cut.blend(), 0.0)
        }
    }

    #[test]
    fn after_daniel_it_takes_a_while_of_calm_and_more_distance() {
        let mut cut = Cut::default();
        run(&mut cut, middle(0), near(), 1.0);
        // Entre o alarme e a folga: ainda não.
        let between = Threat { distance: Some((NEAR + FAR) * 0.5), ..calm() };
        run(&mut cut, middle(0), between, 30.0);
        assert_eq!(cut.blend(), 0.0);
        // Ele aparece e some: a espera recomeça.
        for _ in 0..4 {
            run(&mut cut, middle(0), calm(), CALM_SECONDS * 0.8);
            run(&mut cut, middle(0), near(), 0.1);
            assert_eq!(cut.blend(), 0.0)
        }
        run(&mut cut, middle(0), calm(), CALM_SECONDS + ENTER_SECONDS + 0.1);
        assert_eq!(cut.blend(), 1.0)
    }

    #[test]
    fn recentring_dismisses_the_shot_until_the_area_is_left() {
        let mut cut = Cut::default();
        run(&mut cut, middle(0), calm(), 2.0);
        cut.step(middle(0), calm(), true, STEP);
        run(&mut cut, middle(0), calm(), 3.0);
        assert_eq!(cut.blend(), 0.0);
        run(&mut cut, jogo::v3(-3.0, 0.0, -27.0), calm(), 0.5);
        run(&mut cut, middle(0), calm(), 2.0);
        assert_eq!(cut.blend(), 1.0)
    }

    #[test]
    fn from_one_shot_to_another_it_passes_through_the_following_camera() {
        let mut cut = Cut::default();
        run(&mut cut, middle(4), calm(), 2.0);
        let mut last = (cut.shot(), cut.blend());
        for _ in 0..180 {
            cut.step(middle(5), calm(), false, STEP);
            assert!(cut.shot() == last.0 || last.1 == 0.0 || cut.blend() < 0.01, "trocou no meio");
            last = (cut.shot(), cut.blend())
        }
        assert_eq!(last, (Some(5), 1.0))
    }

    /// No andar de verdade, de quase todo lugar onde se anda na área a câmera enxerga a cabeça de quem joga.
    #[test]
    fn every_shot_sees_almost_all_of_its_area() {
        let plan = jogo::Plan::build(jogo::Font { glyphs: Vec::new() });
        let office = jogo::Office::new(&plan, 7);
        for shot in SHOTS {
            let (mut all, mut seen) = (0, 0);
            let a = shot.area;
            let mut x = a.x + ENTER_MARGIN;
            while x <= a.x + a.width - ENTER_MARGIN {
                let mut z = a.z + ENTER_MARGIN;
                while z <= a.z + a.depth - ENTER_MARGIN {
                    let at = jogo::v3(x, 0.0, z);
                    if jogo::flat_distance(office.grid.nearest_point(at), at) < 0.1 {
                        all += 1;
                        let head = jogo::v3(x, 1.55, z);
                        seen += usize::from(jogo::line_clear(&office.solids, head, shot.eye, WALLS));
                    }
                    z += 0.5
                }
                x += 0.5
            }
            eprintln!("{}: {seen}/{all}", shot.name);
            assert!(all > 0 && seen * 100 >= all * 80, "{}: {seen}/{all}", shot.name)
        }
    }
}

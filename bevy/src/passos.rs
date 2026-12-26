//! O corpo de quem joga: em vez de trocar de animação, mistura todas, cada uma com o seu peso, que muda aos
//! poucos. As de andar, correr e andar agachado dividem a mesma volta, para os pés não brigarem na mistura.

/// Na ordem dos pesos.
pub const CLIPS: [&str; 5] = ["parado", "andando", "correndo", "agachado", "agachado_andando"];
/// Quantos metros cada volta cobre (`extras.metros` do `leo.glb`); zero para as que não andam.
const METRES: [f32; 5] = [0.0, 1.79, 3.23, 0.0, 2.04];
/// Abaixo desta velocidade, em m/s, o corpo mistura o passo com o parado.
const FULL_STEP: f32 = 1.0;
/// Com que pressa os pesos chegam ao pedido.
const BLEND: f32 = 10.0;

#[derive(Default, Clone, Copy)]
pub struct Gait {
    pub weights: [f32; 5],
    /// De 0 a 1, em que ponto da volta.
    pub phase: f32,
    started: bool,
}

/// `crouch` e o resultado vão de 0 a 1; a soma dos pesos é 1.
pub fn wanted(speed: f32, walk: f32, run: f32, crouch: bool) -> [f32; 5] {
    let moving = (speed / FULL_STEP).clamp(0.0, 1.0);
    if crouch {
        return [0.0, 0.0, 0.0, 1.0 - moving, moving];
    }
    let running = ((speed - walk) / (run - walk).max(0.1)).clamp(0.0, 1.0);
    [1.0 - moving, moving * (1.0 - running), moving * running, 0.0, 0.0]
}

impl Gait {
    /// Um quadro: `walked` são os metros andados desde o anterior.
    pub fn step(&mut self, wanted: [f32; 5], walked: f32, delta: f32) {
        let near = if self.started { 1.0 - (-BLEND * delta).exp() } else { 1.0 };
        self.started = true;
        for (now, target) in self.weights.iter_mut().zip(wanted) {
            *now += (target - *now) * near
        }
        let moving: f32 = (0..5).filter(|i| METRES[*i] > 0.0).map(|i| self.weights[i]).sum();
        // Um salto não é andar.
        if moving > 0.001 && walked < 0.5 {
            let metres: f32 = (0..5).map(|i| self.weights[i] * METRES[i]).sum::<f32>() / moving;
            self.phase = (self.phase + walked / metres).rem_euclid(1.0)
        }
    }

    pub fn is_step(clip: usize) -> bool {
        METRES[clip] > 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standing_up_again_leaves_no_trace_of_the_crouch() {
        let mut gait = Gait::default();
        // Agacha, levanta e agacha depressa, e por fim fica de pé.
        for i in 0..40 {
            gait.step(wanted(0.0, 2.3, 3.8, i % 7 < 4), 0.0, 1.0 / 60.0)
        }
        for _ in 0..60 {
            gait.step(wanted(0.0, 2.3, 3.8, false), 0.0, 1.0 / 60.0)
        }
        assert!(gait.weights[0] > 0.999 && gait.weights[3] + gait.weights[4] < 0.001, "{:?}", gait.weights);
        assert!((gait.weights.iter().sum::<f32>() - 1.0).abs() < 0.001)
    }

    #[test]
    fn one_turn_covers_the_metres_of_the_mix() {
        let mut gait = Gait::default();
        gait.step(wanted(2.3, 2.3, 3.8, false), 0.91, 1.0 / 60.0);
        // Um salto de meio metro ou mais não conta.
        assert_eq!(gait.phase, 0.0);
        gait.step(wanted(2.3, 2.3, 3.8, false), 0.4475, 1.0 / 60.0); // um quarto da passada de 1,79 m
        assert!((gait.phase - 0.25).abs() < 0.001, "{}", gait.phase)
    }
}

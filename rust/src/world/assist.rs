//! O que muda na terceira pessoa, em que não dá para apontar com o centro da tela: `E` age no que estiver
//! mais perto, de frente ou de costas; o trabalho demorado começa com um toque e para com outro, com quem
//! joga parado no lugar; e a arma trava no gerente, de qualquer lado.

use crate::prelude::*;

/// Até onde a mão alcança, medido no chão até a caixa do que se usa.
const NEAR: f32 = 1.1;

impl Office {
    /// Quanto falta andar no chão até a caixa, se não há parede no meio.
    fn near(&self, lo: Vec3, hi: Vec3) -> Option<f32> {
        let at = self.player.at;
        let edge = v3(at.x.clamp(lo.x, hi.x), (lo.y + hi.y) * 0.5, at.z.clamp(lo.z, hi.z));
        let gap = v3(edge.x - at.x, 0.0, edge.z - at.z).length();
        // Um pouco antes da caixa: ela encosta na própria parede, ou na própria folha da porta.
        let eye = self.eye();
        let short = edge.lerp(eye, (0.3 / edge.distance(eye).max(0.3)).min(1.0));
        (gap < NEAR && line_clear(&self.solids, eye, short, BLOCKS_BODY)).then_some(gap)
    }

    /// O que `E` usa na terceira pessoa.
    pub fn near_target(&self) -> Option<Target> {
        let mut found: Vec<(Target, Solid)> = self.fixtures_to_use();
        for i in 0..self.doors.len() {
            let d = self.doors[i].spot;
            found.push((Target::Door(i), Solid::centered(d.at.add(Vec3::Y), v3(0.4, 2.0, 0.4), 0)));
        }
        for i in 0..self.closed_hideouts {
            found.push((Target::Place(i), self.closed_hideout_box(i)));
        }
        if self.player.crouching {
            for i in self.closed_hideouts..self.hideouts.len() {
                found.push((Target::Place(i), self.open_desk_box(i)));
            }
        }
        for (i, p) in self.pickups.iter().enumerate().filter(|(_, p)| !p.taken) {
            found.push((Target::Item(i), Solid::centered(p.spot.at.add(v3(0.0, 0.12, 0.0)), v3(0.55, 0.4, 0.55), 0)));
        }
        for (i, l) in self.loose.iter().enumerate() {
            found.push((Target::Loose(i), Solid::centered(l.at.add(v3(0.0, 0.08, 0.0)), v3(0.3, 0.26, 0.3), 0)));
        }
        if self.exit.lock == Lock::Locked {
            found.push((Target::Reader, EXIT.case(v3(1.8, 2.0, 0.3), v3(0.2, 1.0, 0.12))));
        }
        for (i, s) in SECTORS.iter().enumerate() {
            found.push((Target::Breaker(i), s.breaker.case(v3(0.5, 0.75, 0.25), v3(0.0, 1.45, 0.1))));
        }
        if self.is_partner_along() {
            let at = self.evacuees[Who::Deploy.index()].body.at;
            found.push((Target::Coworker(Who::Deploy), Solid::centered(at.add(v3(0.0, 0.9, 0.0)), v3(0.7, 1.8, 0.7), 0)));
        }
        found
            .into_iter()
            .filter_map(|(target, b)| self.near(b.lo, b.hi).map(|gap| (target, gap)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(target, _)| target)
    }

    /// Nome e andamento do trabalho demorado, se ainda há o que fazer nele.
    fn work_of(&self, target: Target) -> Option<(String, f32)> {
        let c = &self.colleagues;
        match target {
            Target::Terminal if self.login.unlocked && c.rollback < 1.0 => {
                Some((format!("rollback do {}", names().deploy_system), c.rollback))
            }
            Target::Monitor if c.report.has_receipt && !c.report.attached => Some(("anexar nota fiscal".to_string(), c.attachment)),
            Target::Totem if !c.renewal.is_done() => Some((format!("renovar {}", names().coworkers[2]), c.renewal.progress)),
            _ => None,
        }
    }

    /// Começa o trabalho demorado, se o alvo for um.
    pub fn start_work(&mut self, target: Target) -> bool {
        let is_work = self.assisted && self.work_of(target).is_some();
        if is_work {
            self.working = Some(target)
        }
        is_work
    }

    /// Um passo do trabalho. Enquanto ele dura, quem joga não anda, e outro `E` o larga.
    pub fn tick_work(&mut self, delta: f32, mut c: Controls) -> Controls {
        let Some(target) = self.working else {
            return c;
        };
        let is_over = !self.assisted || c.use_pressed || self.player.spot.is_some() || self.work_of(target).is_none();
        // O toque que larga não faz mais nada.
        c.use_pressed = false;
        c.use_held = false;
        if is_over {
            self.working = None;
            return c;
        }
        match target {
            Target::Terminal => self.hold_terminal(delta),
            Target::Monitor => self.hold_monitor(delta),
            _ => self.hold_totem(delta),
        }
        self.player.velocity = Vec3::ZERO;
        Controls { ahead: 0.0, right: 0.0, run: false, ..c }
    }

    /// O texto do trabalho: o que `E` começa, ou o que ele para.
    pub fn work_prompt(&self) -> Option<String> {
        if !self.assisted || self.player.spot.is_some() {
            return None;
        }
        if let Some((what, progress)) = self.working.and_then(|target| self.work_of(target)) {
            return Some(format!("[E] Parar: {what} {}%", (progress * 100.0) as usize));
        }
        let (what, progress) = self.work_of(self.near_target()?)?;
        Some(if progress <= 0.0 { format!("[E] {what}") } else { format!("[E] {what} {}%", (progress * 100.0) as usize) })
    }

    /// Quem atira travado vira para ele.
    pub fn face_the_locked(&mut self) {
        if let Some(chest) = self.locked_aim() {
            self.player.yaw = yaw_of(v3(chest.x - self.player.at.x, 0.0, chest.z - self.player.at.z))
        }
    }

    /// Para onde sai o tiro travado: o peito dele, se estiver ao alcance e à vista.
    pub fn locked_aim(&self) -> Option<Vec3> {
        if !self.assisted || !self.daniel.active {
            return None;
        }
        let chest = self.daniel.at.add(v3(0.0, 1.15, 0.0));
        let to = v3(chest.x - self.player.at.x, 0.0, chest.z - self.player.at.z);
        (to.length() < self.showdown.tuning.range && line_clear(&self.solids, self.eye(), chest, BLOCKS_BODY))
            .then_some(chest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 1.0 / 60.0;

    fn office() -> Office {
        let mut o = Office::new(&empty_plan(), 3);
        o.assisted = true;
        o
    }

    fn press() -> Controls {
        Controls { use_pressed: true, ..Controls::default() }
    }

    fn before_the_totem() -> Office {
        let mut o = office();
        let front = TOTEM.point(v3(0.0, 0.0, 0.9));
        o.player.at = v3(front.x, 0.0, front.z);
        // De costas para ele.
        o.player.yaw = yaw_of(o.player.at.sub(TOTEM.at));
        o
    }

    #[test]
    fn an_item_is_taken_with_the_key_from_any_side_and_not_by_passing() {
        let mut o = office();
        let spot = o.pickups[0].spot.at;
        o.player.at = v3(spot.x + 0.6, 0.0, spot.z);
        o.player.yaw = yaw_of(v3(1.0, 0.0, 0.0));
        o.tick_player(STEP, Controls::default());
        assert!(!o.pickups[0].taken);
        o.tick_player(STEP, press());
        assert!(o.pickups[0].taken)
    }

    #[test]
    fn one_press_starts_the_work_and_holds_the_player_and_another_lets_go() {
        let mut o = before_the_totem();
        let stood = o.player.at;
        o.tick_player(STEP, press());
        for _ in 0..30 {
            o.tick_player(STEP, Controls { ahead: 1.0, ..Controls::default() });
        }
        let done = o.colleagues.renewal.progress;
        assert!(done > 0.0 && o.player.at.distance(stood) < 0.01);
        o.tick_player(STEP, press());
        for _ in 0..30 {
            o.tick_player(STEP, Controls { ahead: 1.0, ..Controls::default() });
        }
        assert!(o.working.is_none() && o.player.at.distance(stood) > 0.2);
        assert_eq!(o.colleagues.renewal.progress, done)
    }

    #[test]
    fn the_password_screen_waits_for_the_key() {
        let mut o = office();
        let front = TERMINAL.point(v3(0.0, 0.0, 0.9));
        o.player.at = v3(front.x, 0.0, front.z);
        for _ in 0..30 {
            o.tick_player(STEP, Controls::default());
        }
        assert!(!o.login.is_open)
    }

    #[test]
    fn the_gun_locks_on_him_from_any_side_and_the_shot_turns_the_player() {
        let mut o = office();
        o.player.at = v3(7.4, 0.0, -36.0);
        o.daniel.at = v3(7.4, 0.0, -40.0);
        o.daniel.pose.at = o.daniel.at;
        o.daniel.active = true;
        // Virado um pouco para o lado e para o chão: sem travar, erraria.
        o.player.yaw = yaw_of(o.daniel.at.sub(o.player.at)) + 0.4;
        o.player.pitch = -0.5;
        assert!(o.aim().1);
        o.assisted = false;
        assert!(!o.aim().1);
        o.assisted = true;
        o.player.yaw += std::f32::consts::PI;
        assert!(o.aim().1);
        o.face_the_locked();
        let to = o.daniel.at.sub(o.player.at);
        assert!(angle_difference(o.player.yaw, yaw_of(to)).abs() < 0.01)
    }
}

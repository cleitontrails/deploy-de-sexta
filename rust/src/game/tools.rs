//! Pictures and measurements without anybody at the keyboard.

use crate::gfx::rl::Image;
use crate::prelude::*;
use std::path::Path;
use std::time::{Duration, Instant};

/// The scenes of `shots`, in the order they are saved.
struct Shots<'a> {
    game: &'a mut Game,
    folder: &'a Path,
    /// Only the names with one of these in them; all of them when there are none.
    wanted: &'a [String],
    all_saved: bool,
}

impl Shots<'_> {
    fn save(&mut self, name: &str) {
        if !self.wanted.is_empty() && !self.wanted.iter().any(|part| name.contains(part.as_str())) {
            return;
        }
        self.game.draw();
        let path = self.folder.join(name).with_extension("png");
        let saved = Image::from_render(self.game.renderer.screen).is_some_and(|image| image.save(&path));
        eprintln!("{name}: {} malhas, salvo = {saved}", self.game.renderer.drawn);
        self.all_saved &= saved;
    }

    fn session(&mut self) -> &mut Session {
        &mut self.game.session
    }

    fn office(&mut self) -> &mut Office {
        &mut self.game.session.office
    }

    /// Puts the player somewhere looking at a point, in a fresh attempt.
    fn pose(&mut self, at: Vec3, look: Vec3, torch: bool) {
        self.session().start_attempt();
        self.office().player.at = at;
        self.look(look);
        if torch {
            self.office().player.battery.toggle();
        }
        self.office().player.flicker = 1.0;
    }

    fn look(&mut self, at: Vec3) {
        let controls = Bot::look_at(self.office(), at);
        self.office().tick(TICK, controls);
    }

    fn wait(&mut self, ticks: usize) {
        for _ in 0..ticks {
            self.office().tick(TICK, Controls::default());
        }
    }

    /// Os planos encenados do Bevy (`bevy/src/planos.rs`): dois lugares de cada área.
    fn cameras(&mut self) {
        let places = [
            ("entrada", v3(-5.0, 0.0, -72.0), v3(1.0, 0.0, -75.0)),
            ("corredor", v3(7.5, 0.0, -14.0), v3(7.5, 0.0, -21.0)),
            ("sala-de-vidro", v3(-7.5, 0.0, -87.0), v3(-6.0, 0.0, -91.0)),
            ("reuniao", v3(-19.0, 0.0, -91.0), v3(-26.0, 0.0, -100.0)),
            ("banheiro-feminino", v3(10.2, 0.0, -11.5), v3(13.0, 0.0, -10.5)),
            ("banheiro-masculino", v3(10.2, 0.0, -5.5), v3(13.0, 0.0, -3.5)),
        ];
        for (i, (name, first, second)) in places.into_iter().enumerate() {
            for (letter, at) in [("a", first), ("b", second)] {
                self.pose(at, at.add(v3(-2.0, 1.4, -2.0)), true);
                self.save(&format!("camera-{}{letter}-{name}", i + 1));
            }
        }
        // Com Daniel perto, a câmera que segue.
        self.pose(v3(7.5, 0.0, -14.0), v3(7.5, 1.4, -22.0), true);
        self.office().summon(v3(7.5, 0.0, -21.0), PI);
        self.save("camera-7-daniel-perto");
    }

    fn floor(&mut self) {
        self.save("01-titulo");
        self.pose(START_AT, v3(-9.0, 1.1, -37.0), false);
        self.save("02-inicio");
        self.pose(v3(-9.0, 0.0, -73.5), EXIT.point(v3(0.4, 1.4, 0.0)), true);
        self.save("03-saida");
        self.pose(v3(-3.6, 0.0, -20.5), v3(2.6, 1.0, -18.0), true);
        self.save("04-mesas-lanterna");
        self.pose(WALL_SCREEN.point(v3(0.0, 0.0, 5.0)), WALL_SCREEN.point(v3(0.0, 1.4, 0.0)), false);
        self.save("05-telao");
        self.pose(v3(1.0, 0.0, -72.5), TREE_AT.add(v3(0.0, 1.1, 0.0)), false);
        self.save("07-arvore");
        self.pose(v3(-12.0, 0.0, -137.0), v3(-22.0, 1.0, -146.0), false);
        self.save("08-copa");
        // The sign from the side, where the letters used to sink into the wall.
        self.pose(v3(8.8, 0.0, -71.0), v3(6.1, 2.1, -77.0), false);
        self.session().hud = Hud::default();
        self.save("13-letreiro");
        for (name, stand) in [("14-quadro", POWER_BOARD), ("14-rede", NETWORK_RACK), ("14-ponto", MAIL_DESK)] {
            self.pose(stand.point(v3(0.3, 0.0, 2.2)), stand.point(v3(0.0, 1.4, 0.0)), true);
            self.save(name)
        }
        self.glass_doors()
    }

    /// O acabamento: as vistas que o usuário reprovou, cada coisa presa à parede e cada porta aberta.
    fn finishing(&mut self) {
        let views = [
            ("a-inicio", v3(-3.86, 0.0, -26.62), 42.5),
            ("a-mesas-leste", v3(16.16, 0.0, -35.48), -168.4),
            ("a-porta-46", v3(10.03, 0.0, -54.27), 77.8),
            ("a-vidro-fosco", v3(24.05, 0.0, -65.04), 330.1),
            ("a-mesas-oeste", v3(-17.33, 0.0, -65.17), 355.7),
        ];
        let open_all = |shots: &mut Self| {
            for door in &mut shots.office().doors {
                (door.is_open, door.angle) = (true, door.spot.open_degrees)
            }
        };
        for (name, at, yaw) in views {
            let ahead = forward_of(radians(yaw));
            self.pose(at, at.add(ahead.scale(3.0)).add(v3(0.0, 1.58, 0.0)), true);
            open_all(self);
            self.session().hud = Hud::default();
            self.save(name)
        }
        let mut stands: Vec<(String, Stand)> = Vec::new();
        stands.extend(PHONES.iter().enumerate().map(|(i, s)| (format!("telefone-{i}"), *s)));
        stands.extend(SECTORS.iter().enumerate().map(|(i, s)| (format!("disjuntor-{i}"), s.breaker)));
        stands.extend(JOBS.iter().map(|job| (format!("painel-{job:?}").to_lowercase(), job.stand())));
        for clue in CLUES {
            let place = self.office().clue_place(clue);
            self.pose(place.front, place.at, true);
            self.office().stashes[ST_HR] = true;
            self.save(&format!("a-pista-{clue:?}").to_lowercase())
        }
        for (name, stand) in stands {
            self.pose(stand.point(v3(0.5, 0.0, 1.5)), stand.point(v3(0.0, 1.4, 0.0)), true);
            self.save(&format!("a-{name}"))
        }
        for i in 0..self.office().doors.len() {
            let spot = self.office().doors[i].spot;
            let side = -spot.open_degrees.signum();
            let at = placed_yaw(spot.at, spot.yaw);
            let (from, to) = (at.transform_point3(v3(0.9, 0.0, 2.2 * side)), at.transform_point3(v3(-0.5, 1.3, 0.4 * side)));
            self.pose(from, to, true);
            open_all(self);
            self.session().hud = Hud::default();
            self.save(&format!("a-aberta-{i:02}"))
        }
    }

    /// As trancas: cada porta com a sua luz, as gavetas, os armários, o crachá saindo e os atalhos.
    fn locks(&mut self) {
        let door = |shots: &mut Self, name: &str, i: usize, side: f32, far: f32| {
            let spot = shots.office().doors[i].spot;
            let at = |x: f32, z: f32| placed_yaw(spot.at, spot.yaw).transform_point3(v3(x, 0.0, z * side));
            let (from, look) = (at(0.7, far), at(0.25, 0.0).add(v3(0.0, 1.25, 0.0)));
            shots.office().player.at = from;
            shots.look(look);
            shots.office().player.battery.is_on = true;
            shots.wait(30);
            shots.session().hud = Hud::default();
            shots.save(name)
        };
        for (name, i) in [("t-deposito", D_STORAGE), ("t-cracha", D_FIRE_SOUTH), ("t-eletronica", D_ROOM_5)] {
            self.pose(START_AT, START_AT, true);
            let outside = self.office().doors[i].inside;
            let side = if outside != 0.0 { -outside } else { 1.0 };
            door(self, &format!("{name}-trancada"), i, side, 2.0);
            self.office().unlock_door(i);
            self.office().swing_door(i, true);
            door(self, &format!("{name}-destrancada"), i, side, 2.0);
        }
        for (name, (i, x, z)) in ["t-atalho-recepcao", "t-atalho-noroeste"].into_iter().zip(BARS) {
            self.pose(START_AT, START_AT, true);
            let open_side = self.office().doors[i].side_of(v3(x, 0.0, z));
            door(self, &format!("{name}-barrado"), i, open_side, 2.2);
            door(self, &format!("{name}-pelo-outro-lado"), i, -open_side, 2.2);
            self.office().player.at = v3(x, 0.0, z);
            self.office().use_door(i);
            self.wait(60);
            door(self, &format!("{name}-aberto"), i, open_side, 2.6);
        }
        let near = |shots: &mut Self, name: &str, stand: Stand, back: f32, height: f32| {
            shots.office().player.at = stand.point(v3(0.35, 0.0, back));
            shots.look(stand.point(v3(0.0, height, 0.2)));
            shots.office().player.battery.is_on = true;
            shots.wait(20);
            shots.session().hud = Hud::default();
            shots.save(name)
        };
        self.pose(START_AT, START_AT, true);
        near(self, "t-gaveta-fechada", STASHES[ST_DRAWER].stand, 1.3, 0.8);
        self.office().open_stash(ST_DRAWER);
        near(self, "t-gaveta-com-chave", STASHES[ST_DRAWER].stand, 1.2, 0.8);
        near(self, "t-armario-emperrado", STASHES[ST_HR].stand, 1.7, 0.95);
        self.office().hold_only(Thing::Crowbar);
        self.office().open_stash(ST_HR);
        near(self, "t-armario-forcado", STASHES[ST_HR].stand, 1.7, 0.95);
        near(self, "t-relogio-antes", MAIL_DESK, 1.4, 1.1);
        self.office().finish_job(Job::Mail);
        self.office().cues.clear();
        near(self, "t-cracha-saindo", MAIL_DESK, 1.0, 1.05);
        // O pé de cabra onde ele começa, e a chave da despensa na mesa dela.
        self.pose(v3(11.3, 0.0, -28.2), v3(12.4, 0.0, -28.2), true);
        self.session().hud = Hud::default();
        self.save("t-pe-de-cabra");
        let key = pantry_key_at(self.office().puzzles.solutions.pantry);
        self.office().player.at = key.add(v3(0.0, -key.y, 1.1));
        self.look(key);
        self.wait(10);
        self.session().hud = Hud::default();
        self.save("t-chave-da-despensa")
    }

    /// Daniel behind a door of glass, shut and open, and a box of ammunition from close.
    fn glass_doors(&mut self) {
        self.session().start_attempt();
        let i = self.office().doors.iter().position(|d| d.spot.is_glass).unwrap();
        for (name, open) in [("15-porta-de-vidro", false), ("15-porta-de-vidro-aberta", true)] {
            let spot = self.office().doors[i].spot;
            let side = |x: f32, z: f32| placed_yaw(spot.at, spot.yaw).transform_point3(v3(x, 0.0, z));
            self.pose(side(-0.5, 2.6), side(0.1, -2.0).add(v3(0.0, 1.2, 0.0)), true);
            if self.office().doors[i].is_open != open {
                self.office().use_door(i)
            }
            self.wait(40);
            self.office().summon(side(0.1, -1.9), yaw_of(side(-0.5, 2.6).sub(side(0.1, -1.9))));
            self.wait(4);
            self.session().hud = Hud::default();
            self.office().cues.clear();
            self.save(name)
        }
        self.pose(AMMO_BOXES[0].add(v3(0.2, 0.0, 1.3)), AMMO_BOXES[0].add(v3(0.0, 0.1, 0.0)), true);
        self.office().take_gun();
        self.office().player.at = AMMO_BOXES[0].add(v3(0.2, 0.0, 1.3));
        self.look(AMMO_BOXES[0].add(v3(0.0, 0.1, 0.0)));
        self.session().hud = Hud::default();
        self.save("16-caixa-de-municao")
    }

    fn daniel(&mut self) {
        // At three metres, with the flashlight on him.
        self.pose(v3(7.5, 0.0, -24.0), v3(7.5, 1.5, -20.0), true);
        self.office().summon(v3(7.5, 0.0, -20.8), 0.0);
        self.wait(20);
        self.office().player.flicker = 1.0;
        self.save("09-daniel");
        // Inside a locker, through the slats.
        let i = nearest_hideout(self.office(), v3(-29.6, 0.0, -122.0));
        self.pose(v3(-28.6, 0.0, -122.0), v3(-29.6, 1.4, -122.0), false);
        self.office().enter_hiding(i);
        self.office().summon(v3(-26.6, 0.0, -120.6), PI * 0.5);
        self.wait(20);
        self.save("10-armario");
        // Played until he catches, with the phone in the hand.
        self.pose(v3(7.5, 0.0, -20.0), v3(7.5, 1.6, -14.0), true);
        self.office().take_phone_out();
        self.office().summon(v3(7.5, 0.0, -14.0), 0.0);
        // The first grab: the struggle, the push and what the picture looks like afterwards.
        for _ in 0..900 {
            if self.office().grabbed_left > 0.0 {
                break;
            }
            self.session().play(TICK, Controls::default());
        }
        for (name, steps) in [("11-agarrao-0", 12), ("11-agarrao-1", 50), ("11-agarrao-2", 40), ("11-ferido", 90)] {
            for _ in 0..steps {
                self.session().play(TICK, Controls::default());
            }
            self.save(name);
        }
        for _ in 0..1500 {
            if self.session().screen == Screen::Playing {
                self.session().play(TICK, Controls::default());
            }
        }
        self.session().locked_left = 0.0;
        self.save("11-captura");
        self.all_saved &= self.session().screen == Screen::Caught;
    }

    /// Daniel in everything he does, three metres away, from the front and from the side.
    fn poses(&mut self) {
        let at = v3(7.5, 0.0, -26.6);
        for (name, stance, stride) in [
            ("anda", Stance::Walk, 0.4),
            ("persegue", Stance::Chase, 0.5),
            ("alcanca", Stance::Reach, 0.0),
            ("abaixa", Stance::Stoop, 0.0),
            ("ferido", Stance::Hurt, 0.0),
            ("ajoelha", Stance::Kneel, 0.0),
            ("cai", Stance::Fallen, 1.0),
        ] {
            for (side, yaw) in [("frente", 0.0), ("lado", 100.0)] {
                self.pose(v3(7.5, 0.0, -29.3), at.add(v3(0.0, 1.0, 0.0)), true);
                self.session().hud = Hud::default();
                let o = self.office();
                o.arrived = true;
                o.daniel.pose = Pose { at, yaw: radians(yaw), stance, stride, moving: stance != Stance::Reach };
                self.game.renderer.settle(&mut self.game.session.office);
                self.save(&format!("12-{name}-{side}"));
            }
        }
    }

    /// The same places with the flashlight off and on.
    fn lights(&mut self) {
        let places: [(&str, Vec3, Vec3); 34] = [
            ("mesas", v3(-3.6, 0.0, -20.5), v3(2.6, 1.0, -18.0)),
            ("mesas-oeste", v3(-24.0, 0.0, -30.5), v3(-18.0, 1.0, -36.0)),
            ("mesas-leste", v3(13.0, 0.0, -36.0), v3(22.0, 1.0, -42.0)),
            ("corredor-principal", v3(7.4, 0.0, -30.0), v3(7.4, 1.4, -48.0)),
            ("corredor-oeste", v3(-13.5, 0.0, -69.0), v3(-13.5, 1.4, -84.0)),
            ("corredor-noroeste", v3(-14.0, 0.0, -96.0), v3(-14.0, 1.4, -114.0)),
            ("corredor-do-meio", v3(4.0, 0.0, -95.5), v3(-10.0, 1.3, -95.5)),
            ("recepcao", v3(4.0, 0.0, -69.5), v3(-6.0, 1.0, -77.0)),
            ("recepcao-oeste", v3(-6.0, 0.0, -69.5), v3(-14.0, 1.0, -77.0)),
            ("cafe", v3(0.0, 0.0, -76.0), v3(0.5, 1.0, -81.5)),
            ("elevador", v3(-5.0, 0.0, -76.0), v3(-10.5, 1.4, -76.0)),
            ("servidores", v3(-3.6, 0.0, -83.0), v3(-11.0, 1.2, -83.0)),
            ("sala-da-ti", v3(-17.0, 0.0, -11.0), v3(-23.0, 0.9, -21.0)),
            ("juridico", v3(-16.0, 0.0, -2.6), v3(-25.0, 1.0, -3.0)),
            ("deposito", v3(9.8, 0.0, -28.5), v3(15.0, 1.0, -28.3)),
            ("rh", v3(9.8, 0.0, -20.5), v3(14.0, 1.0, -19.0)),
            ("armarios", v3(11.4, 0.0, -13.4), v3(14.5, 1.2, -14.7)),
            ("banheiro-feminino", v3(10.5, 0.0, -12.0), v3(15.0, 1.0, -9.5)),
            ("banheiro-masculino", v3(10.5, 0.0, -3.0), v3(15.0, 0.9, -6.0)),
            ("auditorio", v3(10.5, 0.0, -69.0), v3(19.0, 1.2, -83.0)),
            ("banheiro-norte", v3(13.0, 0.0, -88.0), v3(22.0, 1.0, -90.5)),
            ("banheiro-acessivel", v3(13.0, 0.0, -100.5), v3(25.0, 1.0, -101.5)),
            ("area-aberta", v3(10.5, 0.0, -86.0), v3(10.5, 1.2, -101.0)),
            ("sala-de-vidro", v3(4.9, 0.0, -88.2), v3(-2.0, 1.1, -91.0)),
            ("sala-de-vidro-oeste", v3(-5.8, 0.0, -87.0), v3(-12.0, 1.0, -92.0)),
            ("reuniao-grande", v3(-19.0, 0.0, -97.0), v3(-25.0, 0.8, -102.0)),
            ("reuniao-norte", v3(-17.0, 0.0, -121.5), v3(-27.0, 1.0, -130.0)),
            ("copa-jogos", v3(-55.5, 0.0, -143.0), v3(-65.0, 0.8, -145.0)),
            ("copa-divisoria", v3(-12.0, 0.0, -139.0), v3(-4.0, 1.0, -148.0)),
            ("copa-balcoes", v3(-33.0, 0.0, -137.0), v3(-46.0, 1.0, -138.0)),
            ("copa-mesas", v3(-7.0, 0.0, -135.0), v3(-20.0, 0.8, -147.0)),
            ("cozinha", v3(-2.0, 0.0, -136.0), v3(6.0, 1.0, -145.0)),
            ("mercadinho", v3(3.0, 0.0, -149.0), v3(8.0, 1.2, -147.0)),
            ("despensa", v3(-32.5, 0.0, -131.5), v3(-45.0, 1.0, -126.0)),
        ];
        for (name, at, look) in places {
            for on in [false, true] {
                self.pose(at, look, on);
                // Without the objective across the picture.
                self.session().hud = Hud::default();
                self.save(&format!("40-{name}-{}", if on { "acesa" } else { "apagada" }));
            }
        }
    }

    /// One picture of each way to shake Daniel off.
    fn tricks(&mut self) {
        let clear = |s: &mut Self| s.session().hud = Hud::default();
        // A mug in the hand, with his attention elsewhere.
        self.pose(v3(-13.5, 0.0, -20.0), v3(-13.5, 1.3, -30.0), false);
        clear(self);
        self.office().hold_only(Thing::Mug);
        self.office().summon(v3(-13.5, 0.0, -31.0), PI);
        self.save("50-arremesso");
        // The door of the human resources between the two of them.
        self.pose(v3(10.0, 0.0, -20.5), v3(9.0, 1.4, -20.5), true);
        clear(self);
        self.office().summon(v3(7.2, 0.0, -20.5), -PI * 0.5);
        self.save("51-porta-aberta");
        self.office().slam_door();
        for _ in 0..12 {
            let o = self.office();
            o.tick_doors(TICK);
        }
        self.pass_cues();
        self.save("51-porta-batida");
        for (name, off) in [("52-disjuntor-antes", false), ("52-disjuntor-depois", true)] {
            self.pose(SECTORS[0].breaker.point(v3(0.7, 0.0, 1.0)), SECTORS[0].breaker.point(v3(0.0, 1.5, 0.0)), false);
            clear(self);
            self.office().summon(v3(-9.0, 0.0, -40.5), 0.0);
            if off {
                self.office().use_breaker(0);
                self.wait(6);
                self.pass_cues();
            }
            self.save(name);
        }
        let i = self.office().closed_hideouts + 4;
        let place = self.office().hideouts[i].place;
        self.pose(place.entrance, place.at.add(v3(0.0, 0.4, 0.0)), true);
        clear(self);
        for _ in 0..40 {
            self.office().tick(TICK, Controls { crouch: true, ..Controls::default() });
        }
        let look = Bot::look_at(self.office(), place.at.add(v3(0.0, 0.4, 0.0)));
        self.office().tick(TICK, Controls { crouch: true, ..look });
        self.save("53-mesa-antes");
        self.office().enter_hiding(i);
        let him = place.entrance.add(v3(1.6, 0.0, 0.0));
        self.office().summon(him, PI);
        self.pass_cues();
        self.save("53-mesa-embaixo");
    }

    /// A locker he saw the player get into.
    fn warnings(&mut self) {
        let entrance = self.office().hideouts[0].place.entrance;
        self.pose(entrance, entrance, false);
        let o = self.office();
        o.summon(o.grid.nearest_point(entrance.add(v3(0.0, 0.0, 3.0))), PI);
        o.daniel.brain.start_chase(Reason::Sight);
        o.enter_hiding(0);
        self.session().hud = Hud::default();
        self.save("55-visto-entrando");
    }

    /// The gun beside the exit, the fight and his end, played by the real shots.
    fn showdown(&mut self) {
        let front = GUN_CASE.point(v3(0.7, 0.0, 2.3));
        self.pose(front, GUN_CASE.point(v3(0.5, 1.4, 0.0)), true);
        self.session().hud = Hud::default();
        self.save("60-caixa-fechada");
        let o = self.office();
        o.without_daniel();
        for job in JOBS {
            o.finish_job(job);
        }
        o.player.at = front;
        self.wait(50);
        self.look(GUN_CASE.point(v3(0.5, 1.4, 0.0)));
        self.pass_cues();
        self.session().hud.message_left = 0.0;
        self.session().hud.notice_left = 0.0;
        self.save("60-caixa-aberta");
        self.office().player.at = GUN_CASE.point(v3(0.1, 0.0, 1.0));
        self.look(GUN_CASE.point(v3(0.0, 1.35, 0.1)));
        self.session().hud = Hud::default();
        self.save("60-pegar-a-arma");
        self.office().take_gun();
        self.office().summon(v3(7.4, 0.0, -28.4), 0.0);
        self.office().player.at = v3(7.4, 0.0, -32.0);
        self.look(v3(7.4, 1.3, -28.4));
        self.pass_cues();
        self.save("61-confronto");
        for hit in 1..=6 {
            self.office().showdown.rounds = 4 - (hit - 1) % 4;
            self.office().showdown.stun_left = 9.0;
            let chest = self.office().daniel.at.add(v3(0.0, 1.25, 0.0));
            self.look(chest);
            self.office().tick(TICK, Controls { fire_pressed: true, ..Controls::default() });
            self.wait(if hit == 1 { 9 } else { 24 });
            self.session().hud = Hud::default();
            self.pass_cues();
            match hit {
                1 => self.save("62-acerto"),
                3 => {
                    self.wait(24);
                    self.save("63-de-joelhos")
                }
                6 => self.save("65-caindo"),
                _ => {}
            }
            if hit < 6 {
                self.wait(40);
            }
        }
        self.all_saved &= self.office().showdown.has_fallen();
        self.wait(200);
        self.office().player.at = v3(6.7, 0.0, -30.0);
        let him = self.office().daniel.at;
        self.look(him.add(v3(0.0, 0.1, 0.5)));
        self.save("65-caido");
        self.badge();
        self.session().play_time = 611.0;
        self.session().locked_left = 0.0;
        self.save("66-vitoria");
        // Out of ammunition, with a box in sight.
        self.pose(v3(7.3, 0.0, -39.4), AMMO_BOXES[0], true);
        self.office().take_gun();
        self.office().summon(v3(6.6, 0.0, -46.6), PI);
        self.office().showdown.rounds = 0;
        self.wait(10);
        self.session().hud = Hud::default();
        self.save("64-sem-municao");
        // A message in the middle of the fight covers neither the ammunition nor the way to the box.
        self.office().showdown.rounds = 0;
        let hud = &mut self.session().hud;
        hud.sender = names().access.clone();
        hud.message = "Seu crachá não saiu do prédio. Hora extra não autorizada.".to_string();
        hud.message_left = 5.0;
        self.save("64-sem-municao-celular");
        self.session().hud = Hud::default();
    }

    /// From his pocket to the door, and out.
    fn badge(&mut self) {
        let at = Errand::Badge.stand(self.office());
        self.office().player.at = at;
        let look = Errand::Badge.aim(self.office());
        self.look(look);
        self.save("67-cracha-no-bolso");
        self.office().take_badge();
        let at = Errand::Reader.stand(self.office());
        self.office().player.at = at;
        self.office().use_reader();
        self.wait(90);
        self.office().player.at = EXIT.point(v3(0.0, 0.0, -1.1));
        self.wait(2);
        self.pass_cues();
        self.all_saved &= self.session().screen == Screen::Won;
    }

    /// From the first flames to the door of the stairs, and what happens to whoever stays.
    fn fire(&mut self) {
        let begin = |s: &mut Self, at: Vec3, look: Vec3, torch: bool| {
            s.pose(at, look, torch);
            let o = s.office();
            o.without_daniel();
            for job in JOBS {
                o.finish_job(job);
            }
            o.mission.fell_daniel();
            o.later.clear();
            o.cues.clear();
            o.take_badge();
            s.pass_cues();
        };
        let calm = |s: &mut Self| {
            s.session().hud.message_left = 0.0;
        };
        begin(self, v3(7.4, 0.0, -24.0), v3(7.4, 1.2, -14.0), true);
        self.wait(300);
        self.session().hud.update(1.0);
        self.save("70-fogo-comeca");
        begin(self, v3(7.4, 0.0, -14.0), v3(7.4, 1.2, -40.0), false);
        let fire = self.office().fire.as_mut().unwrap();
        for piece in fire.pieces.iter_mut().filter(|p| p.zone == Z_MAIN_CORRIDOR) {
            piece.starts = if (-31.0..-20.0).contains(&piece.area.z) { 0.0 } else { 60.0 };
        }
        self.wait(420);
        calm(self);
        self.save("71-caminho-fechado");
        self.office().player.at = v3(7.4, 0.0, -16.6);
        self.office().hold_only(Thing::Extinguisher);
        for (i, ticks) in [1, 30, 50, 60].into_iter().enumerate() {
            for _ in 0..ticks {
                self.office().tick(TICK, Controls { fire_held: true, ..Controls::default() });
            }
            calm(self);
            self.save(&format!("71-extintor-{i}"));
        }
        begin(self, v3(2.0, 0.0, -30.0), v3(-6.0, 1.2, -16.0), false);
        let fire = self.office().fire.as_mut().unwrap();
        for piece in fire.pieces.iter_mut().filter(|p| p.zone == 0) {
            piece.starts = if piece.area.z > -24.5 { 4.0 } else { 60.0 };
        }
        self.wait(600);
        calm(self);
        self.save("72-fogo-nas-mesas");
        begin(self, v3(-2.0, 0.0, -71.0), EXIT.point(v3(0.4, 1.4, 0.0)), true);
        let fire = self.office().fire.as_mut().unwrap();
        fire.age = fire.deadline - 6.0;
        self.wait(20);
        calm(self);
        self.save("73-saida-em-chamas");
        self.wait(700);
        self.pass_cues();
        self.session().locked_left = 0.0;
        self.session().hud = Hud::default();
        self.save("74-morte-no-fogo");
        self.all_saved &= self.session().screen == Screen::Caught;
    }

    /// A planta de papel: caída no corredor, em branco, com o que se descobre e cada ala.
    fn plan(&mut self) {
        // No chão, antes de achar: de quem sai de onde a noite começa, de perto e no escuro.
        for (name, at, torch) in [
            ("da-porta", v3(5.0, 0.0, -25.5), true),
            ("do-corredor", v3(7.4, 0.0, -21.5), true),
            ("perto", v3(7.3, 0.0, -26.2), true),
            ("perto-apagada", v3(7.3, 0.0, -26.2), false),
        ] {
            self.pose(at, PLAN_AT, torch);
            self.office().without_daniel();
            self.wait(40);
            self.look(PLAN_AT);
            self.pass_cues();
            self.session().hud = Hud::default();
            self.save(&format!("79-planta-{name}"));
        }
        // De quem passa pela porta olhando para a parede: ela aparece ao lado do corpo.
        for (name, at, look) in
            [("entrando", v3(6.4, 0.0, -25.2), v3(8.9, 0.5, -25.6)), ("passando", v3(7.0, 0.0, -24.0), v3(7.6, 0.3, -27.0))]
        {
            self.pose(at, look, true);
            self.office().without_daniel();
            self.wait(40);
            self.look(look);
            self.pass_cues();
            self.session().hud = Hud::default();
            self.save(&format!("79-planta-{name}"));
        }
        // Acabou de pegar: abre em branco e diz a tecla.
        self.office().take_find(Find::Plan);
        self.office().player.paper.raise = 1.0;
        self.pass_cues();
        self.save("80-mapa-achado");
        self.session().hud = Hud::default();
        self.save("80-mapa-em-branco");
        // No meio da noite: portas tentadas, dois painéis vistos, um feito, um papel que falta.
        self.pose(v3(-3.0, 0.0, -25.5), v3(-3.0, 1.5, -35.0), true);
        self.office().without_daniel();
        self.office().pockets.take(Find::Plan);
        for zone in [Z_CENTRE_DESKS, Z_MAIN_CORRIDOR, Z_RECEPTION, Z_WEST_CORRIDOR, Z_IT] {
            self.office().visited[zone] = true
        }
        for door in [D_STORAGE, D_FIRE_SOUTH, D_LEGAL] {
            self.office().doors[door].tried = true
        }
        for job in [Job::Mail, Job::Power] {
            self.office().open_panel(job);
            self.office().close_panel();
        }
        self.office().finish_job(Job::Mail);
        self.pass_cues();
        self.each_wing("81-mapa-no-meio");
        // Tudo descoberto, e ele em cada ala.
        self.office().visited = [true; ZONES.len()];
        for door in &mut self.office().doors {
            door.tried = true
        }
        self.office().finish_job(Job::Power);
        self.pass_cues();
        self.each_wing("82-mapa-cheio");
        for (name, at) in [
            ("copa", v3(-40.0, 0.0, -143.0)),
            ("norte", v3(-14.0, 0.0, -112.0)),
            ("centro", v3(-4.0, 0.0, -72.0)),
            ("sul", v3(-13.5, 0.0, -30.0)),
            ("beirada", v3(14.0, 0.0, -1.0)),
        ] {
            self.office().player.at = at;
            self.office().player.paper = PaperMap::held(Wing::of(at));
            self.save(&format!("83-mapa-estando-{name}"));
        }
        // Com o que se diz por cima, e no meio de abrir.
        self.session().hud.take(&Cue::Notice("Trancada. Leitor de crachá.".to_string()), 5.0);
        self.save("84-mapa-com-aviso");
        self.session().hud = Hud::default();
        self.office().player.paper.raise = 0.55;
        self.save("84-mapa-abrindo");
        self.office().player.battery.is_on = false;
        self.office().player.paper.raise = 1.0;
        self.save("84-mapa-sem-lanterna");
        // O fogo marca o trecho que fecha a saída.
        self.pose(v3(7.4, 0.0, -30.0), v3(7.4, 1.5, -40.0), true);
        self.office().without_daniel();
        self.office().start_fire();
        self.wait(1000);
        self.office().visited = [true; ZONES.len()];
        self.session().hud = Hud::default();
        self.office().player.paper = PaperMap::held(Wing::Floor);
        self.save("84-mapa-com-fogo");
        self.office().player.paper = PaperMap::default();
    }

    fn each_wing(&mut self, name: &str) {
        self.session().hud = Hud::default();
        for wing in WINGS {
            self.office().player.paper = PaperMap::held(wing);
            self.save(&format!("{name}-{}", format!("{wing:?}").to_lowercase()));
        }
        self.office().player.paper = PaperMap::default();
    }

    /// O celular: cada página, a pista de cada painel e a mensagem que chega com ele na mão.
    fn phone(&mut self) {
        self.pose(v3(-4.0, 0.0, -72.0), v3(-14.0, 1.5, -72.0), true);
        self.office().without_daniel();
        self.session().hud = Hud::default();
        for (page, name) in
            [(PhonePage::Messages, "mensagens"), (PhonePage::Clues, "pistas"), (PhonePage::Objectives, "objetivos")]
        {
            self.office().player.handset = Handset { page, ..Handset::held(1.0) };
            self.save(&format!("c-pagina-{name}-vazia"));
        }
        for clue in CLUES {
            self.office().puzzles.read_clue(clue);
        }
        for (page, name) in [(PhonePage::Clues, "pistas"), (PhonePage::Objectives, "objetivos")] {
            for screen in [0, 1] {
                self.office().player.handset = Handset { page, scroll: screen, ..Handset::held(1.0) };
                self.save(&format!("c-pagina-{name}-{screen}"));
            }
        }
        self.pose(v3(-4.0, 0.0, -72.0), v3(-14.0, 1.5, -72.0), true);
        self.office().without_daniel();
        // Diante do painel de rede: o celular abre na pista dele, e o painel a tem ao lado.
        for job in JOBS {
            let name = ["disjuntores", "cabos", "terminal", "teclado"][job.index()];
            self.pose(v3(-4.0, 0.0, -72.0), v3(-14.0, 1.5, -72.0), true);
            let front = Errand::Task(job).stand(self.office());
            let aim = Errand::Task(job).aim(self.office());
            self.pose(front, aim, true);
            self.office().without_daniel();
            for clue in CLUES {
                self.office().puzzles.read_clue(clue);
            }
            self.session().hud = Hud::default();
            self.office().take_phone_out();
            self.office().player.handset.raise = 1.0;
            self.save(&format!("c-pista-no-celular-{name}"));
            self.office().player.handset = Handset::default();
            self.office().open_panel(job);
            self.wait(2);
            for _ in 0..3 {
                if let Some(press) = self.office().known_press() {
                    self.office().press_panel(job, press);
                }
            }
            self.pass_cues();
            self.session().hud = Hud::default();
            self.save(&format!("c-painel-com-pista-{name}"));
        }
        self.office().player.handset = Handset::default();
        self.office().pack = Pack { is_open: true, ..Pack::default() };
        for find in FINDS {
            self.office().pockets.take(find);
        }
        self.office().mission.has_badge = true;
        self.save("c-trancas-bolsos");
        self.office().pack = Pack::default();
        self.pose(v3(-4.0, 0.0, -72.0), v3(-14.0, 1.5, -72.0), true);
        self.office().without_daniel();
        // A mensagem chega com ele na mão, junto de um aviso e de uma legenda.
        self.office().player.handset = Handset::held(1.0);
        self.office().post(Mail::new("Diretoria", line_of(FROM_THE_BOARD, 0), About::News));
        self.wait(2);
        self.pass_cues();
        self.session().hud.take(&Cue::Notice("Saia do fogo!".to_string()), 5.0);
        self.save("c-chega-nos-objetivos");
        self.office().player.handset.page = PhonePage::Messages;
        self.save("c-chega-nas-mensagens");
        self.office().player.handset = Handset::default();
        self.save("c-guardado-com-mensagem");
    }

    /// The four panels, the papers where they lie, one of them in close and the page of the phone.
    fn puzzles(&mut self) {
        for (i, job) in JOBS.into_iter().enumerate() {
            self.pose(v3(-4.0, 0.0, -72.0), v3(-14.0, 1.5, -72.0), true);
            let front = Errand::Task(job).stand(self.office());
            let aim = Errand::Task(job).aim(self.office());
            self.pose(front, aim, true);
            self.office().without_daniel();
            self.office().open_panel(job);
            self.wait(2);
            self.session().hud = Hud::default();
            let name = ["disjuntores", "cabos", "terminal", "teclado"][i];
            self.save(&format!("90-painel-{name}"));
            // Com algo feito e com os papéis lidos.
            for clue in CLUES {
                self.office().puzzles.read_clue(clue);
            }
            let presses = match job {
                Job::Power => 6,
                Job::Network => 9,
                Job::Mail => 8,
                Job::Screen => 5,
            };
            for _ in 0..presses {
                if let Some(press) = self.office().known_press() {
                    self.office().press_panel(job, press);
                }
            }
            self.pass_cues();
            self.session().hud = Hud::default();
            self.save(&format!("90-painel-{name}-meio"));
        }
        for clue in CLUES {
            let name = format!("{clue:?}").to_lowercase();
            self.pose(v3(-4.0, 0.0, -72.0), v3(-14.0, 1.5, -72.0), true);
            let front = Errand::Read(clue).stand(self.office());
            let at = self.office().clue_place(clue).at;
            self.pose(front, at, true);
            self.office().without_daniel();
            self.wait(20);
            self.look(at);
            self.session().hud = Hud::default();
            self.save(&format!("91-lugar-{name}"));
            self.office().read_clue(clue);
            self.pass_cues();
            self.session().hud = Hud::default();
            self.save(&format!("92-papel-{name}"));
        }
        self.pose(v3(-4.0, 0.0, -72.0), v3(-14.0, 1.5, -72.0), true);
        for clue in CLUES {
            self.office().puzzles.read_clue(clue);
        }
        self.session().hud = Hud::default();
        self.office().player.handset = Handset { page: PhonePage::Clues, ..Handset::held(1.0) };
        self.save("93-pistas-no-celular");
        self.office().player.handset = Handset::default();
    }

    /// Achar os papéis: o lampejo de longe, o painel sem a pista, o que se procura no celular e na planta.
    fn search(&mut self) {
        // O primeiro papel, a três distâncias, com a lanterna apagada e acesa, no auge do lampejo.
        let paper = self.office().clue_place(Clue::PostIt).at;
        for gap in [3.0, 8.0, 12.0] {
            for (suffix, torch) in [("apagada", false), ("acesa", true)] {
                self.pose(v3(paper.x, 0.0, paper.z + gap - 0.05), paper, torch);
                self.office().without_daniel();
                // O auge do lampejo deste papel, pela ordem dele entre os que piscam.
                let turn = self.office().glint_spots().iter().position(|(_, clue)| *clue == Some(Clue::PostIt)).unwrap();
                self.office().elapsed = 100.0 * GLINT_PERIOD - turn as f32 * 0.37 + GLINT_FLASH * 0.5;
                self.session().hud = Hud::default();
                self.save(&format!("96-papel-a-{gap}m-{suffix}"));
            }
        }
        // O começo da noite, com o que se diz.
        self.session().start_attempt();
        self.office().without_daniel();
        self.office().elapsed = 100.0 * GLINT_PERIOD + GLINT_FLASH * 0.5;
        self.session().take_cues();
        self.save("97-comeco-da-noite");
        for (job, name) in [(Job::Power, "disjuntores"), (Job::Mail, "terminal")] {
            let front = Errand::Task(job).stand(self.office());
            let aim = Errand::Task(job).aim(self.office());
            self.pose(front, aim, true);
            self.office().without_daniel();
            self.office().open_panel(job);
            self.pass_cues();
            self.session().hud = Hud::default();
            self.save(&format!("98-sem-pista-{name}"));
        }
        // Dois painéis abertos sem nada lido e um papel já achado.
        self.pose(v3(-3.0, 0.0, -25.5), v3(-3.0, 1.5, -35.0), true);
        self.office().without_daniel();
        for job in [Job::Mail, Job::Power] {
            self.office().open_panel(job);
            self.office().close_panel();
        }
        self.office().puzzles.read_clue(Clue::MailStart);
        self.office().visited = [true; ZONES.len()];
        self.session().hud = Hud::default();
        for (screen, name) in [(0, "a"), (1, "b")] {
            self.office().player.handset = Handset { page: PhonePage::Clues, scroll: screen, ..Handset::held(1.0) };
            self.save(&format!("99-pistas-a-procurar-{name}"));
        }
        self.office().player.handset = Handset::default();
        for (wing, name) in [(Wing::Floor, "andar"), (Wing::South, "sul"), (Wing::North, "norte")] {
            self.office().player.paper = PaperMap::held(wing);
            self.save(&format!("99-mapa-com-marca-{name}"));
        }
        self.office().player.paper = PaperMap::default();
        // A plaquinha da sala 4, que dá para o corredor principal: de perto e de longe, com e sem a lanterna.
        let spots: Vec<DoorSpot> = self.office().doors.iter().map(|d| d.spot).collect();
        let plate = room_plates(&spots).into_iter().find(|p| zone_number(p.zone) == 4).expect("há a sala 4");
        for (name, off, aim, torch) in [
            ("encostado", v3(0.6, 0.0, 0.25), v3(0.0, 0.0, 0.0), true),
            ("perto", v3(0.9, 0.0, 0.9), v3(0.0, 0.0, -0.8), true),
            ("perto-apagada", v3(0.9, 0.0, 0.9), v3(0.0, 0.0, -0.8), false),
            ("longe", v3(0.9, 0.0, 5.0), v3(0.0, 0.0, -0.8), true),
        ] {
            let stand = plate.at.add(off);
            let aim = plate.at.add(aim);
            self.pose(v3(stand.x, 0.0, stand.z), aim, torch);
            self.office().without_daniel();
            self.wait(40);
            self.look(aim);
            self.session().hud = Hud::default();
            self.save(&format!("99-plaquinha-{name}"));
        }
    }

    /// The movements of the hands and of the body, picture by picture.
    fn movements(&mut self) {
        self.pose(v3(-4.0, 0.0, -72.0), v3(-14.0, 1.5, -72.0), true);
        self.office().visited[2] = true;
        self.session().hud = Hud::default();
        for (i, raise) in [0.2, 0.35, 0.5, 0.65, 0.8, 0.92].into_iter().enumerate() {
            self.office().player.battery.turn_off();
            self.office().player.handset = Handset::held(raise);
            self.save(&format!("82-celular-{i}"));
        }
        self.pose(v3(-4.0, 0.0, -72.0), v3(-14.0, 1.5, -72.0), true);
        self.office().player.handset = Handset { page: PhonePage::Messages, ..Handset::held(1.0) };
        self.save("89-notas");
        self.receive("Diretoria", line_of(FROM_THE_BOARD, 0));
        self.save("89-notas-e-mensagem");
        self.session().hud = Hud::default();
        self.office().player.handset = Handset::default();
        self.pose(v3(-4.0, 0.0, -72.0), v3(-14.0, 1.5, -72.0), true);
        for thing in THINGS {
            self.office().hold_only(thing);
            self.save(&format!("85-na-mao-{thing:?}").to_lowercase());
        }
        self.office().hold_only(Thing::Coffee);
        for (i, drinking) in [1.15, 0.8, 0.4].into_iter().enumerate() {
            self.office().pack.drinking = drinking;
            self.save(&format!("86-bebe-{i}"));
        }
        let pack = &mut self.office().pack;
        *pack = Pack { is_open: true, cursor: 1, ..Pack::default() };
        for thing in [Thing::Extinguisher, Thing::Key, Thing::Coffee, Thing::Fuse] {
            self.office().stow(Carried { thing, charge: 0.6 });
        }
        self.save("87-mochila");
        let text = "Sem energia no andar: use a lanterna (F). Saída só com crachá. O seu está no bolso do";
        self.receive("Portaria", &format!("{text} {}.", names().manager));
        self.session().hud.take(&Cue::Notice("Saia do fogo!".to_string()), 5.0);
        self.save("87-mochila-com-mensagem");
        self.session().hud = Hud::default();
        self.office().pack = Pack { is_open: true, ..Pack::default() };
        self.office().stow(Carried { thing: Thing::Stapler, charge: 1.0 });
        self.office().stow(Carried { thing: Thing::Mug, charge: 1.0 });
        self.save("87-mochila-meio-vazia");
        self.office().pack = Pack::default();
        for (name, fused) in [("88-setor-antes", false), ("88-setor-com-fusivel", true)] {
            self.pose(v3(-13.5, 0.0, -8.0), v3(-13.5, 1.4, -40.0), false);
            self.session().hud = Hud::default();
            if fused {
                self.office().hold_only(Thing::Fuse);
                self.office().use_breaker(0);
                self.wait(30);
            }
            self.session().hud = Hud::default();
            self.save(name);
        }
        let desk = self.office().closed_hideouts + 4;
        for (name, i) in [("83-armario", nearest_hideout(self.office(), v3(13.4, 0.0, -14.6))), ("84-mesa", desk)] {
            let place = self.office().hideouts[i].place;
            let start = placed_yaw(place.at, place.yaw).transform_point3(v3(0.35, 0.0, 1.5));
            self.pose(start, place.at.add(v3(0.0, 1.0, 0.0)), true);
            self.session().hud = Hud::default();
            self.office().start_hiding(i);
            for part in 0..6 {
                self.save(&format!("{name}-entra-{part}"));
                self.wait(14);
            }
            self.wait(30);
            self.office().start_leaving(true);
            for part in 0..4 {
                self.wait(11);
                self.save(&format!("{name}-sai-{part}"));
            }
            self.wait(30);
        }
    }

    /// Every area of the floor, from a point every 12 m of it, to the four sides, with and without the
    /// flashlight. Only when asked for by name: `scripts/varredura-de-fundo.sh` looks in them for the
    /// background showing through.
    fn sweep(&mut self) {
        if !self.wanted.iter().any(|part| part.contains("varredura")) {
            return;
        }
        for (i, zone) in ZONES.iter().enumerate() {
            let a = zone.area;
            let count = (a.width.max(a.depth) / 12.0).ceil().max(1.0) as usize;
            for part in 0..count {
                let along = (part as f32 + 0.5) / count as f32;
                let (x, z) = if a.width >= a.depth { (along, 0.5) } else { (0.5, along) };
                for torch in [false, true] {
                    self.pose(v3(a.x + a.width * x, 0.0, a.z + a.depth * z), Vec3::ZERO, torch);
                    let at = self.office().player.at;
                    let stand = self.office().grid.nearest_point(at);
                    for (side, way) in
                        [v3(0.0, 0.0, -4.0), v3(4.0, 0.0, 0.0), v3(0.0, 0.0, 4.0), v3(-4.0, 0.0, 0.0)].into_iter().enumerate()
                    {
                        self.office().player.at = stand;
                        self.look(stand.add(way).add(v3(0.0, 1.6, 0.0)));
                        self.session().hud = Hud::default();
                        let state = if torch { "acesa" } else { "apagada" };
                        self.save(&format!("varredura-{i:02}-{part}-{side}-{state}"));
                    }
                }
            }
        }
    }

    /// An urgent message, with the small phone already up.
    fn receive(&mut self, sender: &str, text: &str) {
        let message = Cue::Message { sender: sender.to_string(), text: text.to_string(), urgent: true };
        self.session().hud.take(&message, 5.0);
    }

    /// Puts on the screen what the simulation has just told.
    fn pass_cues(&mut self) {
        self.session().take_cues();
    }

    /// The printer and the chest of each safe room, the screen of the chest and the title with "Continuar".
    fn havens(&mut self) {
        let shots = [
            ("95-salvar-deposito", v3(11.0, 0.0, -28.2), SAVE_SPOTS[0]),
            ("95-salvar-despensa", v3(-32.2, 0.0, -128.3), SAVE_SPOTS[1]),
            ("96-bau-deposito", v3(13.6, 0.0, -29.1), CHESTS[0]),
            ("96-bau-despensa", v3(-33.0, 0.0, -126.0), CHESTS[1]),
        ];
        for (name, from, stand) in shots {
            for (suffix, torch) in [("", true), ("-sem-lanterna", false)] {
                self.pose(from, stand.point(v3(0.0, 0.7, 0.3)), torch);
                self.office().without_daniel();
                self.session().hud = Hud::default();
                self.save(&format!("{name}{suffix}"));
            }
        }
        self.pose(SAVE_SPOTS[1].point(v3(0.9, 0.0, 1.3)), SAVE_SPOTS[1].point(v3(0.0, 0.8, 0.3)), false);
        self.office().without_daniel();
        self.session().hud = Hud::default();
        self.save("95-salvar-perto");
        // As whoever comes in sees it.
        for (name, from, stand) in [
            ("95-salvar-porta-deposito", v3(9.55, 0.0, -29.0), SAVE_SPOTS[0]),
            ("95-salvar-porta-despensa", v3(-32.5, 0.0, -132.3), SAVE_SPOTS[1]),
        ] {
            self.pose(from, stand.point(v3(0.0, 0.8, 0.3)), false);
            self.office().without_daniel();
            self.session().hud = Hud::default();
            self.save(name);
        }
        // From the corridor: the wall over the doors and beside them.
        let storage = v3(DOORS[1].0, 1.9, DOORS[1].1);
        for (name, door) in [("99-porta-fora", false), ("99-porta-fora-aberta", true)] {
            self.pose(storage.add(v3(-2.6, -1.9, 1.2)), storage, true);
            self.office().without_daniel();
            if door {
                self.office().swing_door(1, true);
                self.wait(90);
                self.look(storage);
            }
            self.session().hud = Hud::default();
            self.save(name);
        }
        self.pose(v3(13.7, 0.0, -28.0), CHESTS[0].point(v3(0.0, 0.5, 0.3)), true);
        self.session().hud = Hud::default();
        let o = self.office();
        o.without_daniel();
        o.open_chest();
        for (slot, thing) in [(0, Thing::Extinguisher), (1, Thing::Coffee)] {
            o.pack.slots[slot] = Some(Carried { thing, charge: 1.0 });
        }
        for (slot, thing) in [(0, Thing::Fuse), (1, Thing::Key), (2, Thing::Stapler)] {
            o.chest.slots[slot] = Some(Carried { thing, charge: 1.0 });
        }
        self.save("97-bau-aberto");
        self.session().saved = Some(Snapshot::default());
        self.session().show_title();
        self.save("98-titulo-continuar");
        self.session().saved = None;
    }

    /// Daniel down the corridor, far enough to test that he still reads. Last, so that no other number moves.
    fn far_away(&mut self) {
        for (name, torch) in [("90-daniel-15m", true), ("90-daniel-15m-sem-lanterna", false)] {
            self.pose(v3(7.5, 0.0, -13.0), v3(7.5, 1.4, -28.0), torch);
            self.session().hud = Hud::default();
            let o = self.office();
            o.arrived = true;
            let at = v3(7.5, 0.0, -28.0);
            o.daniel.pose = Pose { at, yaw: 0.0, stance: Stance::Walk, stride: 0.4, moving: true };
            self.game.renderer.settle(&mut self.game.session.office);
            self.save(name);
        }
    }

    /// Os gestos do corpo, e quem se esconde atrás e embaixo dos móveis. Depois de tudo, pelo mesmo motivo.
    /// Cada sala fechada: em pé em dois lugares e escondido em cada tipo de esconderijo; e um de cada fora delas.
    fn rooms(&mut self) {
        let is_closed = |i: usize| ZONES[i].is_room && !has_glass(i);
        for zone in (0..ZONES.len()).filter(|i| is_closed(*i)) {
            let a = ZONES[zone].area;
            let name = format!("sala-{zone:02}-{}", ZONES[zone].name.to_lowercase().replace(' ', "-"));
            let spot = |fx: f32, fz: f32| v3(a.x + a.width * fx, 0.0, a.z + a.depth * fz);
            for (n, (fx, fz)) in [(0.35, 0.3), (0.65, 0.75)].into_iter().enumerate() {
                self.pose(spot(0.5, 0.5), spot(0.5, 0.0), true);
                let at = self.office().grid.nearest_point(spot(fx, fz));
                self.office().player.at = at;
                self.wait(30);
                self.session().hud = Hud::default();
                self.save(&format!("{name}-em-pe-{n}"));
            }
            // Nas salas seguras, também junto da impressora e do baú.
            if let Some(i) = HAVEN_ZONES.iter().position(|haven| *haven == zone) {
                self.pose(spot(0.5, 0.5), spot(0.5, 0.0), true);
                let beside = SAVE_SPOTS[i].at.lerp(CHESTS[i].at, 0.5);
                let at = self.office().grid.nearest_point(beside);
                self.office().player.at = at;
                self.wait(30);
                self.session().hud = Hud::default();
                self.save(&format!("{name}-em-pe-salvar"));
            }
        }
        // Escondido: o primeiro de cada tipo em cada sala fechada, e um de cada fora delas.
        self.pose(v3(-4.0, 0.0, -72.0), v3(-14.0, 1.5, -72.0), false);
        let mut seen = Vec::new();
        let mut wanted = Vec::new();
        for (i, hideout) in self.office().hideouts.iter().enumerate() {
            let place = hideout.place;
            let room = zone_of(place.entrance).filter(|zone| is_closed(*zone));
            if !seen.contains(&(room, place.low)) {
                seen.push((room, place.low));
                let kind = if place.low { "mesa" } else { "armario" };
                let room = room.map_or("fora".to_string(), |z| format!("{z:02}-{}", ZONES[z].name.to_lowercase()));
                wanted.push((i, format!("sala-{}-escondido-{kind}", room.replace(' ', "-"))));
            }
        }
        for (i, name) in wanted {
            self.pose(v3(-4.0, 0.0, -72.0), v3(-14.0, 1.5, -72.0), false);
            self.office().player.at = self.office().hideouts[i].place.entrance;
            self.wait(5);
            self.office().start_hiding(i);
            self.wait(90);
            self.session().hud = Hud::default();
            self.save(&name);
        }
    }

    fn gestures(&mut self) {
        let (at, look) = (v3(-4.0, 0.0, -72.0), v3(-14.0, 1.5, -72.0));
        for (name, torch, raise, drinking, hurt) in [
            ("g-lanterna", true, 0.0, 0.0, false),
            ("g-ler-meio", false, 0.5, 0.0, false),
            ("g-ler", false, 1.0, 0.0, false),
            ("g-cafe-1", false, 0.0, 1.1, false),
            ("g-cafe-2", false, 0.0, 0.7, false),
            ("g-ferido", false, 0.0, 0.0, true),
            ("g-ferido-lanterna", true, 0.0, 0.0, true),
        ] {
            self.pose(at, look, torch);
            self.session().hud = Hud::default();
            self.office().player.handset = if raise > 0.0 { Handset::held(raise) } else { Handset::default() };
            if drinking > 0.0 {
                self.office().hold_only(Thing::Coffee);
                self.office().pack.drinking = drinking;
            }
            if hurt {
                let life = &mut self.office().life;
                life.hurt(life.quarters - 1);
            }
            self.save(name);
        }
        self.pose(at, look, false);
        let life = &mut self.office().life;
        life.hurt(life.quarters - 1);
        for i in 0..4 {
            for _ in 0..9 {
                self.office().tick(TICK, Controls { ahead: 1.0, ..Controls::default() });
            }
            self.session().hud = Hud::default();
            self.save(&format!("g-manca-{i}"));
        }
        let low = |o: &Office, open: bool| {
            (0..o.hideouts.len()).find(|i| o.hideouts[*i].place.low && o.hideouts[*i].place.open == open)
        };
        for (name, open) in [("g-mesa-aberta", true), ("g-mesa-fechada", false)] {
            let Some(i) = low(self.office(), open) else { continue };
            let place = self.office().hideouts[i].place;
            let start = placed_yaw(place.at, place.yaw).transform_point3(v3(0.35, 0.0, 1.5));
            self.pose(start, place.at.add(v3(0.0, 1.0, 0.0)), true);
            self.session().hud = Hud::default();
            self.office().start_hiding(i);
            for part in 0..4 {
                self.wait(14);
                self.save(&format!("{name}-entra-{part}"));
            }
            self.wait(60);
            self.session().hud = Hud::default();
            self.save(&format!("{name}-dentro"));
            self.office().start_leaving(true);
            for part in 0..2 {
                self.wait(16);
                self.save(&format!("{name}-sai-{part}"));
            }
        }
        // A cabeça virada para um item no chão, de cada lado, e para o Daniel.
        let at_head = v3(7.5, 0.0, -29.3);
        for (name, item, daniel) in [
            ("g-olha-nada", None, None),
            ("g-olha-esquerda", Some(v3(-1.6, 0.9, -0.6)), None),
            ("g-olha-direita", Some(v3(1.6, 0.9, -0.6)), None),
            ("g-olha-daniel", None, Some(v3(-3.0, 0.0, -2.5))),
        ] {
            self.pose(at_head, at_head.add(v3(0.0, 1.4, -6.0)), true);
            self.session().hud = Hud::default();
            let o = self.office();
            o.loose.clear();
            o.pickups.truncate(1);
            o.pickups[0].spot.at = at_head.add(item.unwrap_or(v3(0.0, 0.0, 40.0)));
            if let Some(daniel) = daniel {
                o.arrived = true;
                o.daniel.pose.at = at_head.add(daniel);
            }
            eprintln!("{name}: {:?}", o.interest(None));
            self.save(name);
        }
        // Agachado no aberto: parado e no meio de um passo.
        let low = Controls { crouch: true, ..Controls::default() };
        for (name, ahead) in [("g-agachado", 0.0), ("g-agachado-andando", 1.0)] {
            self.pose(at, look, false);
            for i in 0..90 {
                self.office().tick(TICK, Controls { ahead: if i < 60 { 0.0 } else { ahead }, ..low });
            }
            self.session().hud = Hud::default();
            self.save(name);
        }
        // Atrás de um móvel: parado e agachado a mesa esconde, de pé não.
        for (name, height) in [("g-atras-mesa", DESK_HEIGHT), ("g-atras-balcao", 0.96), ("g-atras-divisoria", 1.25)] {
            let found = self
                .office()
                .solids
                .iter()
                .find(|s| (s.hi.y - height).abs() < 0.01 && s.lo.y < 0.1 && s.hi.x - s.lo.x > 1.2 && s.hi.z - s.lo.z < 2.0);
            let Some(solid) = found.copied() else {
                eprintln!("{name}: nenhum móvel com essa altura");
                continue;
            };
            let x = (solid.lo.x + solid.hi.x) * 0.5;
            let at = v3(x, 0.0, solid.hi.z + 0.45);
            for (suffix, crouching) in [("abaixo", true), ("acima", false)] {
                self.pose(at, v3(x, 1.2, solid.lo.z - 2.0), false);
                for _ in 0..60 {
                    self.office().tick(TICK, Controls { crouch: crouching, ..Controls::default() });
                }
                self.session().hud = Hud::default();
                self.save(&format!("{name}-{suffix}"));
            }
        }
    }

    fn menus(&mut self) {
        self.session().screen = Screen::Paused;
        self.save("30-pausa");
        self.session().in_options = true;
        self.save("31-opcoes");
        self.session().in_options = false;
    }
}

/// Plays in the place of a person for a while, and takes note of every picture.
pub struct Pilot {
    scene: Scenario,
    left: f32,
    bot: Bot,
    goal: usize,
    /// How long each picture took to be made, without the wait for the next.
    times: Vec<Duration>,
}

#[derive(Clone, Copy, PartialEq)]
enum Scenario {
    Title,
    Pause,
    /// Standing at the desk where the game begins.
    Still,
    /// Around the floor with the flashlight on and Daniel after them.
    Chased,
    /// The same with the gun in the hand and all the blood there can be.
    Fight,
    /// The whole floor on fire around somebody that it does not kill.
    Fire,
}

const ROUND: [Vec3; 4] = [v3(1.5, 0.0, -45.5), v3(7.4, 0.0, -40.0), v3(7.4, 0.0, -13.0), v3(-6.4, 0.0, -10.5)];

/// The same to the north: the glass rooms, the canteen and the corridors.
const NORTH_ROUND: [Vec3; 5] =
    [v3(-13.5, 0.0, -95.0), v3(-13.5, 0.0, -130.0), v3(-3.0, 0.0, -137.0), v3(7.5, 0.0, -120.0), v3(7.5, 0.0, -92.0)];

/// A new attempt with the flashlight on and Daniel already on the floor.
fn begin_round(s: &mut Session) {
    s.start_attempt();
    s.office.player.battery.toggle();
    s.office.summon(v3(-9.0, 0.0, -15.0), 0.0);
}

fn begin_fight(s: &mut Session) {
    begin_round(s);
    let o = &mut s.office;
    o.take_gun();
    let near = o.player.at.add(v3(0.0, 1.2, 0.0));
    while o.showdown.specks.len() < MAX_SPECKS {
        o.showdown.hits = 0;
        o.hit_daniel(near);
    }
}

/// Everything burns within a few seconds.
fn begin_fire(s: &mut Session) {
    s.start_attempt();
    let o = &mut s.office;
    o.without_daniel();
    o.player.battery.toggle();
    o.start_fire();
    for piece in &mut o.fire.as_mut().unwrap().pieces {
        piece.starts = 0.0;
    }
}

impl Pilot {
    /// None when the time is over.
    pub fn input(&mut self, s: &mut Session, delta: f32) -> Option<Input> {
        self.left -= delta;
        if self.left <= 0.0 {
            return None;
        }
        if matches!(self.scene, Scenario::Chased | Scenario::Fight | Scenario::Fire) {
            if let Some(fire) = &mut s.office.fire {
                fire.heat = 0.0;
            }
            if s.screen != Screen::Playing {
                match self.scene {
                    Scenario::Fight => begin_fight(s),
                    Scenario::Fire => begin_fire(s),
                    _ => begin_round(s),
                }
                self.goal = 0;
            }
            if Bot::is_at(&s.office, ROUND[self.goal]) {
                self.goal = (self.goal + 1) % ROUND.len();
            }
            let controls = self.bot.walk_to(&s.office, ROUND[self.goal], false, delta);
            return Some(Input { controls, ..Input::default() });
        }
        Some(Input::default())
    }

    pub fn note(&mut self, took: Duration) {
        self.times.push(took);
    }
}

fn milliseconds(time: Duration) -> f64 {
    time.as_secs_f64() * 1000.0
}

impl Game {
    /// False when one of them could not be saved.
    pub fn shots(&mut self, folder: &Path, wanted: &[String]) -> bool {
        let mut shots = Shots { game: self, folder, wanted, all_saved: true };
        shots.floor();
        shots.cameras();
        shots.daniel();
        shots.poses();
        shots.lights();
        shots.tricks();
        shots.warnings();
        shots.showdown();
        shots.fire();
        shots.plan();
        shots.phone();
        shots.movements();
        shots.puzzles();
        shots.search();
        shots.menus();
        shots.far_away();
        shots.gestures();
        shots.rooms();
        shots.havens();
        shots.locks();
        shots.finishing();
        shots.sweep();
        shots.all_saved
    }

    /// Plays a scene in the same loop as the real game. False when there is no such scene.
    pub fn measure(&mut self, name: &str, frame_limit: u32, seconds: f32) -> bool {
        let scene = match name {
            "titulo" => Scenario::Title,
            "pausa" => Scenario::Pause,
            "parado" => Scenario::Still,
            "celular" | "mochila" => Scenario::Still,
            "daniel" => Scenario::Chased,
            "confronto" => Scenario::Fight,
            "fogo" => Scenario::Fire,
            _ => {
                eprintln!("deploy: as cenas são titulo, pausa, parado, celular, mochila, daniel, confronto e fogo");
                return false;
            }
        };
        if frame_limit == 0 || !(seconds > 0.0 && seconds.is_finite()) {
            eprintln!("deploy: os quadros por segundo e a duração precisam ser maiores que zero");
            return false;
        }
        self.session.settings.frame_limit = frame_limit;
        match scene {
            Scenario::Title => {}
            Scenario::Pause | Scenario::Still => self.session.start_attempt(),
            Scenario::Chased => begin_round(&mut self.session),
            Scenario::Fight => begin_fight(&mut self.session),
            Scenario::Fire => begin_fire(&mut self.session),
        }
        if scene == Scenario::Pause {
            self.session.go(Screen::Paused);
        }
        let o = &mut self.session.office;
        if name == "celular" {
            o.take_phone_out()
        }
        if name == "mochila" {
            o.pack.is_open = true;
            for thing in [Thing::Extinguisher, Thing::Key, Thing::Coffee, Thing::Fuse] {
                o.stow(Carried { thing, charge: 1.0 });
            }
        }
        let mut pilot = Pilot { scene, left: seconds, bot: Bot::default(), goal: 0, times: Vec::with_capacity(8192) };
        self.run(Some(&mut pilot));
        let mut times = pilot.times;
        times.sort();
        if times.is_empty() {
            eprintln!("0 quadros: a duração é curta demais para medir");
            return true;
        }
        let at = |part: f64| milliseconds(times[((times.len() - 1) as f64 * part) as usize]);
        eprintln!("{} quadros: mediana {:.1} ms, 99% {:.1} ms, pior {:.1} ms", times.len(), at(0.5), at(0.99), at(1.0));
        true
    }

    /// Walks through both halves of the floor and through the fire with the simulation running, as fast as the machine can.
    pub fn bench(&mut self) {
        self.bench_round("mesas", &ROUND);
        self.bench_round("norte", &NORTH_ROUND);
        self.bench_round("fogo", &ROUND)
    }

    fn bench_round(&mut self, name: &str, round: &[Vec3]) {
        match name {
            "fogo" => begin_fire(&mut self.session),
            _ => begin_round(&mut self.session),
        }
        if name == "norte" {
            self.session.office.player.at = round[round.len() - 1];
            self.session.office.summon(v3(-13.5, 0.0, -112.0), PI);
        }
        let mut bot = Bot::default();
        let mut slowest = Duration::ZERO;
        let mut thinking = Duration::ZERO;
        let (mut frames, mut meshes) = (0, 0);
        let began = Instant::now();
        for &goal in round {
            for _ in 0..1500 {
                let o = &mut self.session.office;
                if Bot::is_at(o, goal) || !o.running {
                    break;
                }
                let start = Instant::now();
                let controls = bot.walk_to(o, goal, false, TICK);
                o.tick(TICK, controls);
                if let Some(fire) = &mut o.fire {
                    fire.heat = 0.0;
                }
                thinking += start.elapsed();
                o.cues.clear();
                self.draw();
                self.present();
                slowest = slowest.max(start.elapsed());
                meshes += self.renderer.drawn;
                frames += 1;
            }
        }
        let seconds = began.elapsed().as_secs_f64();
        eprintln!(
            "{name}: {frames} quadros em {seconds:.2} s: média {:.1} FPS, pior quadro {:.1} ms, {} malhas por quadro, simulação {:.0} µs por passo",
            f64::from(frames) / seconds,
            milliseconds(slowest),
            meshes / frames.max(1) as usize,
            milliseconds(thinking) * 1000.0 / f64::from(frames.max(1))
        );
    }
}

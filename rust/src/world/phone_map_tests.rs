//! O que o mapa do celular mostra, e o que as páginas dizem.

use crate::prelude::*;

fn font() -> Font {
    Font::parse(include_str!("../../../assets/fonts/deploy_pixel.fnt"))
}

fn night() -> Office {
    let mut o = new_office(1);
    o.without_daniel();
    o
}

fn inside_of(zone: usize) -> Vec3 {
    let a = ZONES[zone].area;
    v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5)
}

/// As paredes do mapa são as do andar: cada pedaço tem parede ou vidro sólido no meio.
#[test]
fn phone_map_walls_are_the_ones_of_the_world() {
    let mut o = night();
    o.visited = [true; ZONES.len()];
    let plan = Plan::build(font());
    let map = o.phone_map();
    assert!(map.walls.len() > WALLS.len());
    for wall in &map.walls {
        let middle = wall.from.add(wall.to).scale(0.5).add(v3(0.0, 1.0, 0.0));
        let solid = plan.solids.iter().any(|s| {
            middle.x >= s.lo.x - 0.16
                && middle.x <= s.hi.x + 0.16
                && middle.z >= s.lo.z - 0.16
                && middle.z <= s.hi.z + 0.16
                && s.lo.y <= 1.0
                && s.hi.y >= 1.0
        });
        assert!(solid, "nada em {:?} a {:?}", wall.from, wall.to);
    }
    assert!(map.doors.len() == o.doors.len() && map.walls.iter().any(|w| w.is_glass) && map.walls.iter().any(|w| !w.is_glass));
}

#[test]
fn phone_map_begins_with_the_outline_and_fills_with_what_is_visited() {
    let mut o = night();
    o.visited = [false; ZONES.len()];
    let blank = o.phone_map();
    assert!(blank.floors.is_empty() && blank.named.is_empty() && blank.doors.is_empty() && blank.symbols.is_empty());
    // O contorno vai de uma ponta à outra do andar.
    let reach = |pick: fn(&MapWall) -> f32| blank.walls.iter().map(pick).fold(0.0_f32, |a, b| a.max(b));
    assert!(reach(|w| -w.from.z) > 152.0 && reach(|w| -w.from.x) > 71.0 && reach(|w| w.to.x) > 26.0);
    o.visited[Z_HR] = true;
    let some = o.phone_map();
    assert!(some.walls.len() > blank.walls.len() && some.named == [Z_HR] && !some.floors.is_empty() && !some.doors.is_empty());
}

#[test]
fn phone_map_tells_open_shut_locked_unlocked_and_barred_doors_apart() {
    let mut o = night();
    o.set_locks();
    o.visited = [true; ZONES.len()];
    let state = |o: &Office, i: usize| o.door_state(i);
    // Sem tranca nenhuma.
    let free = (0..o.doors.len()).find(|i| bolt_of(*i) == Bolt::Free).expect("há porta comum");
    o.doors[free].is_open = false;
    assert!(state(&o, free) == DoorState::Closed);
    // Com tranca: trancada, depois destrancada, depois aberta.
    let i = D_STORAGE;
    assert!(state(&o, i) == DoorState::Locked);
    o.unlock_door(i);
    assert!(state(&o, i) == DoorState::Unlocked);
    o.doors[i].is_open = true;
    assert!(state(&o, i) == DoorState::Open);
    // O atalho barrado, até se tirar a barra; e a que o Daniel trancou.
    o.doors[D_RECEPTION].is_open = false;
    o.doors[D_FIRE_SOUTH].is_open = false;
    assert!(state(&o, D_RECEPTION) == DoorState::Barred);
    o.unlock_door(D_RECEPTION);
    assert!(state(&o, D_RECEPTION) == DoorState::Unlocked);
    o.doors[D_FIRE_SOUTH].his_lock = true;
    assert!(state(&o, D_FIRE_SOUTH) == DoorState::Locked);
    let spot = o.doors[i].spot.at;
    assert!(o.phone_map().doors.iter().any(|d| d.at == spot && d.state == DoorState::Open));
}

#[test]
fn phone_map_marks_what_matters_and_never_the_boss() {
    let mut o = new_office(1);
    o.visited = [false; ZONES.len()];
    assert!(o.phone_map().symbols.is_empty());
    o.visited = [true; ZONES.len()];
    let symbols = o.phone_map().symbols;
    let count = |f: fn(&Symbol) -> bool| symbols.iter().filter(|(_, s)| f(s)).count();
    assert!(count(|s| matches!(s, Symbol::Job { done: false, .. })) == JOBS.len());
    assert!(count(|s| *s == Symbol::Save) == 2 && count(|s| *s == Symbol::Exit) == 1);
    o.finish_job(Job::Power);
    assert!(o.phone_map().symbols.iter().any(|(_, s)| *s == Symbol::Job { job: Job::Power, done: true }));
}

#[test]
fn phone_map_of_the_whole_floor_fits_and_the_close_one_follows() {
    let whole = MapView::of(v3(20.0, 0.0, -5.0), (0.0, 0.0), true);
    let corners = [(FLOOR_BOUNDS.x, FLOOR_BOUNDS.z), (FLOOR_BOUNDS.x + FLOOR_BOUNDS.width, 0.0)];
    for (x, z) in corners {
        assert!(whole.shows(whole.to_screen(v3(x, 0.0, z))), "{x} {z}");
    }
    // Quase um ponto por metro: uma sala de 9 m ainda tem 8 pontos.
    assert!(whole.scale > 0.85, "{}", whole.scale);
    for zone in 0..ZONES.len() {
        let at = inside_of(zone);
        let view = MapView::of(at, (0.0, 0.0), false);
        let (x, y) = view.to_screen(at);
        assert!(view.shows((x - 5.0, y - 5.0)) && view.shows((x + 5.0, y + 5.0)), "{}", ZONES[zone].name);
    }
}

/// Os nomes ficam dentro da sala deles e nenhum cai em cima de outro.
#[test]
fn phone_map_names_fit_inside_their_rooms() {
    let mut o = night();
    o.visited = [true; ZONES.len()];
    let (font, map) = (font(), o.phone_map());
    let mut seen = std::collections::HashSet::new();
    for zone in 0..ZONES.len() {
        let view = MapView::of(inside_of(zone), (0.0, 0.0), false);
        let names = placed_names(&font, &map, &view);
        let boxes: Vec<(f32, f32, f32, f32, &str)> = names
            .iter()
            .map(|(text, x, y)| {
                let size = font.layout(text, 0.0, true);
                (x - size.width * 0.5, *y, size.width, size.height, text.as_str())
            })
            .collect();
        for (i, a) in boxes.iter().enumerate() {
            seen.insert(a.4.to_string());
            assert!(view.shows((a.0 + 0.5, a.1 + 0.5)) && view.shows((a.0 + a.2 - 0.5, a.1 + a.3 - 0.5)), "{}", a.4);
            for b in &boxes[i + 1..] {
                let apart = a.0 + a.2 <= b.0 || b.0 + b.2 <= a.0 || a.1 + a.3 <= b.1 || b.1 + b.3 <= a.1;
                assert!(apart, "{} em cima de {} perto de {}", a.4, b.4, ZONES[zone].name);
            }
        }
    }
    for expected in ["Sala 3", "Recepção", "RH", "Copa", "Auditório"] {
        assert!(seen.iter().any(|s| s.replace('\n', " ") == expected), "{expected}: {seen:?}");
    }
    assert!(placed_names(&font, &map, &MapView::of(Vec3::ZERO, (0.0, 0.0), true)).is_empty());
}

fn with_phone() -> Office {
    let mut o = night();
    o.player.handset = Handset::held(1.0);
    o
}

fn press(o: &mut Office, c: Controls) {
    o.tick(STEP, c)
}

fn space(o: &mut Office) {
    press(o, Controls { fire_pressed: true, ..Controls::default() })
}

#[test]
fn phone_pages_go_round_with_space() {
    let mut o = with_phone();
    let mut pages = vec![o.player.handset.page];
    for _ in 0..PHONE_PAGES.len() {
        space(&mut o);
        pages.push(o.player.handset.page)
    }
    use PhonePage::*;
    assert!(pages == [Map, Messages, Clues, Objectives, Map], "{pages:?}");
}

#[test]
fn phone_arrows_pan_the_map_and_z_and_x_change_the_view() {
    let mut o = with_phone();
    o.player.at = v3(-6.0, 0.0, -72.0);
    let from = o.player.at;
    for _ in 0..30 {
        press(&mut o, Controls { pan: (1.0, 0.0), ..Controls::default() });
    }
    assert!(o.player.handset.pan.0 > 4.0 && o.player.at == from, "{:?}", o.player.handset.pan);
    press(&mut o, Controls { center_pressed: true, ..Controls::default() });
    assert!(o.player.handset.pan == (0.0, 0.0));
    press(&mut o, Controls { zoom_pressed: true, ..Controls::default() });
    assert!(o.player.handset.whole_floor);
    // No andar inteiro não há o que correr.
    press(&mut o, Controls { pan: (1.0, 0.0), ..Controls::default() });
    assert!(o.player.handset.pan == (0.0, 0.0));
    // Contra a beirada as setas não acumulam: a contrária responde na hora.
    press(&mut o, Controls { zoom_pressed: true, ..Controls::default() });
    for _ in 0..600 {
        press(&mut o, Controls { pan: (1.0, 0.0), ..Controls::default() });
    }
    let held = o.player.handset.pan.0;
    press(&mut o, Controls { pan: (-1.0, 0.0), ..Controls::default() });
    assert!(o.player.handset.pan.0 < held);
}

#[test]
fn phone_counts_the_unread_messages_until_their_page_is_seen() {
    let mut o = with_phone();
    // O que a noite já mandou chega e é visto antes.
    stay(&mut o, 40.0);
    o.speech.see();
    o.player.handset.new_from = o.speech.read.len();
    o.send("Portaria", "Primeira");
    o.send("Diretoria", "Segunda");
    stay(&mut o, 20.0);
    assert!(o.unread_messages() == 2, "{}", o.unread_messages());
    space(&mut o);
    assert!(o.player.handset.page == PhonePage::Messages && o.unread_messages() == 0);
    // A mais nova primeiro, as duas marcadas como novas desta vez.
    let entries = o.page_entries(PhonePage::Messages);
    assert!(entries[0].heading == "* Diretoria" && entries[1].heading == "* Portaria");
}

#[test]
fn phone_lists_scroll_one_entry_at_a_time_and_stop_at_the_ends() {
    let mut o = with_phone();
    o.player.handset.page = PhonePage::Objectives;
    let last = o.page_entries(PhonePage::Objectives).len() - 1;
    let step = |o: &mut Office, list_step| press(o, Controls { list_step, ..Controls::default() });
    step(&mut o, -1);
    assert!(o.player.handset.scroll == 0);
    for _ in 0..20 {
        step(&mut o, 1);
    }
    assert!(o.player.handset.scroll == last);
    space(&mut o);
    assert!(o.player.handset.scroll == 0);
}

#[test]
fn phone_objectives_say_what_is_left_in_plain_words() {
    let mut o = night();
    let entries = o.page_entries(PhonePage::Objectives);
    assert!(entries[0].heading == "Agora" && entries[0].text.contains("quadro geral é obrigatório"));
    assert!(entries.iter().filter(|e| e.tone != Tone::Done).count() > JOBS.len());
    o.finish_job(Job::Power);
    assert!(o.page_entries(PhonePage::Objectives).iter().any(|e| e.tone == Tone::Done));
}

#[test]
fn phone_title_names_a_numbered_room_as_the_map_does() {
    let zone = Z_HALL_3;
    let title = map_title(inside_of(zone));
    assert_eq!(title, map_labels(zone)[0]);
}

fn clue_page(o: &Office) -> Vec<Entry> {
    o.page_entries(PhonePage::Clues)
}

fn read_everything(o: &mut Office) {
    for clue in CLUES {
        o.puzzles.read_clue(clue);
    }
}

#[test]
fn phone_clues_show_the_cable_drawing_first_once_it_is_read() {
    let mut o = night();
    o.puzzles.read_clue(Clue::PostIt);
    assert!(clue_page(&o).iter().all(|e| e.extra != Extra::Diagram));
    o.puzzles.read_clue(Clue::Diagram);
    let first = &clue_page(&o)[0];
    assert!(first.extra == Extra::Diagram && first.job == Some(Job::Network), "{}", first.heading);
}

#[test]
fn phone_clues_show_what_each_paper_says_never_only_its_name() {
    let mut o = night();
    read_everything(&mut o);
    let s = o.puzzles.solutions;
    let spaced = |digits: &[u8]| digits.iter().map(|d| d.to_string()).collect::<Vec<_>>().join(" ");
    let page = clue_page(&o);
    let of = |job| page.iter().find(|e| e.job == Some(job)).expect("há a pista").text.clone();
    assert_eq!(of(Job::Mail), spaced(&s.terminal));
    assert_eq!(of(Job::Screen), spaced(&s.keypad));
    assert_eq!(of(Job::Power), spaced(&s.breakers.map(|b| b + 1)));
    assert!(page.iter().all(|e| e.heading != "Lidos"));
}

#[test]
fn phone_taken_out_before_a_panel_opens_on_its_clue() {
    let mut o = night();
    read_everything(&mut o);
    for job in JOBS {
        o.player.at = Errand::Task(job).stand(&o);
        o.player.handset = Handset::default();
        o.take_phone_out();
        let hand = o.player.handset;
        assert!(hand.page == PhonePage::Clues, "{job:?}");
        assert!(clue_page(&o)[hand.scroll].job == Some(job), "{job:?}");
    }
    // Longe de qualquer painel, fica na página em que estava.
    o.player.at = v3(-4.0, 0.0, -30.0);
    o.player.handset = Handset::default();
    o.take_phone_out();
    assert!(o.player.handset.page == PhonePage::Map);
}

#[test]
fn phone_tab_with_the_panel_open_goes_to_the_clue_of_that_panel() {
    let mut o = night();
    read_everything(&mut o);
    o.player.at = Errand::Task(Job::Network).stand(&o);
    o.open_panel(Job::Network);
    press(&mut o, Controls { phone_pressed: true, ..Controls::default() });
    assert!(o.panel.is_none() && o.player.handset.page == PhonePage::Clues);
    assert!(clue_page(&o)[o.player.handset.scroll].extra == Extra::Diagram);
}

#[test]
fn phone_panel_has_its_clue_beside_it_once_read() {
    let mut o = night();
    assert!(JOBS.iter().all(|job| o.clue_card(*job).is_none()));
    // Saber o que procurar não é saber a resposta.
    o.open_panel(Job::Network);
    o.close_panel();
    assert!(o.clue_card(Job::Network).is_none());
    read_everything(&mut o);
    for job in JOBS {
        assert!(o.clue_card(job).is_some_and(|e| e.job == Some(job)), "{job:?}");
    }
    assert!(o.clue_card(Job::Network).is_some_and(|e| e.extra == Extra::Diagram));
}

#[test]
fn phone_map_names_never_sit_on_a_wall_or_a_door() {
    let mut o = night();
    o.visited = [true; ZONES.len()];
    let map = o.phone_map();
    let font = font();
    let mut seen = std::collections::HashSet::new();
    for zone in 0..ZONES.len() {
        let a = ZONES[zone].area;
        let view = MapView::of(v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5), (0.0, 0.0), false);
        for (text, x, y) in placed_names(&font, &map, &view) {
            let size = font.layout(&text, 0.0, true);
            // A caixa da tinta: a linha tem folga em cima e embaixo.
            let (left, right) = (x - size.width * 0.5, x + size.width * 0.5);
            let (top, bottom) = (y + 2.0, y + size.height - 2.0);
            let crosses = |from: Vec3, to: Vec3| {
                let ((ax, ay), (bx, by)) = (view.to_screen(from), view.to_screen(to));
                ax.min(bx) < right && ax.max(bx) > left && ay.min(by) < bottom && ay.max(by) > top
            };
            assert!(map.walls.iter().all(|w| !crosses(w.from, w.to)), "{text} sobre parede, vendo {}", ZONES[zone].name);
            assert!(map.doors.iter().all(|d| !crosses(d.at, d.at)), "{text} sobre porta, vendo {}", ZONES[zone].name);
            seen.insert(text);
        }
    }
    // Os três setores de mesas continuam com nome em algum ponto.
    assert!(seen.contains("Mesas"), "{seen:?}");
}

use super::*;
use std::fs;
use susuki::sound::{Clip, RATE};

fn temp_file(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("harmony-arena-{}-{name}", std::process::id()))
}
const PLAYING: Context = Context {
    hero: Some(Scorch),
    taken: [false; HEROES.len()],
    online: false,
    hosting: false,
    room: true,
    picker: false,
};

fn panel(settings: &mut Settings, size: V, input: UiInput) -> Action {
    let mut ui = Ui::default();
    ui.clear(size);
    let result = settings.panel(&mut ui, &input, PLAYING);
    for quad in &ui.quads {
        let [x, y, w, h] = quad.rect;
        assert!(
            x >= 0. && y >= 0. && x + w <= size[0] + 0.5 && y + h <= size[1] + 0.5,
            "quad {:?} outside {size:?}",
            quad.rect
        );
    }
    result
}
fn click(x: f32, y: f32) -> UiInput {
    UiInput {
        click: true,
        pointer: Some([x, y]),
        ..Default::default()
    }
}

#[test]
fn teammate_portraits_do_not_close_the_menu_or_queue_a_switch() {
    let mut settings = Settings {
        open: true,
        ..Default::default()
    };
    let mut ctx = PLAYING;
    ctx.taken[Elder as usize] = true;
    let mut ui = Ui::default();
    ui.clear([320., 180.]);
    settings.panel(&mut ui, &UiInput::default(), ctx);
    let [x, y, w, h] = ui
        .quads
        .iter()
        .find(|q| q.uv[0] == Elder as usize as f32 * 144. && q.uv[2..] == [40., 40.])
        .unwrap()
        .rect;
    ui.clear([320., 180.]);
    settings.panel(&mut ui, &click(x + w * 0.5, y + h * 0.5), ctx);
    assert!(settings.open && settings.pending_hero.is_none());
}

#[test]
fn silver_storm_is_switchable_in_local_and_online_matches() {
    for size in [[320., 180.], [414., 736.], [448., 352.], [800., 450.], [1920., 1080.]] {
        for online in [false, true] {
            let mut settings = Settings { open: true, ..Default::default() };
            let ctx = Context { online, ..PLAYING };
            let mut ui = Ui::default();
            ui.clear(size);
            settings.panel(&mut ui, &UiInput::default(), ctx);
            let faces: Vec<_> = ui.quads.iter().filter(|q| q.uv[2..] == [40., 40.]).collect();
            assert_eq!(faces.len(), HEROES.len());
            for pair in faces.windows(2) {
                assert!(pair[0].rect[0] + pair[0].rect[2] < pair[1].rect[0]);
            }
            let last = faces[Boran as usize];
            let [x, y, w, h] = last.rect;
            assert_eq!(last.uv[0], Boran as usize as f32 * 144.);
            assert!(x > 0. && y > 0. && x + w < size[0] && y + h < size[1]);
            ui.clear(size);
            settings.panel(&mut ui, &click(x + w * 0.5, y + h * 0.5), ctx);
            assert_eq!(settings.pending_hero, Some(Boran));
            assert!(!settings.open);
        }
    }
}

#[test]
fn the_entire_audio_panel_and_all_hero_choices_fit_even_small_windows() {
    for size in [
        [320., 180.],
        [360., 204.],
        [380., 700.],
        [448., 352.],
        [512., 288.],
        [802., 452.],
        [960., 540.],
        [1366., 768.],
        [1920., 1080.],
        [3840., 2160.],
    ] {
        let mut settings = Settings {
            open: true,
            ..Default::default()
        };
        let mut ui = Ui::default();
        ui.clear(size);
        settings.panel(&mut ui, &UiInput::default(), PLAYING);
        let faces: Vec<_> = ui
            .quads
            .iter()
            .filter(|q| q.uv[2..] == [40., 40.])
            .map(|q| (q.rect, q.uv[0]))
            .collect();
        assert_eq!(faces.len(), HEROES.len());
        for (&hero, ([x, y, w, h], offset)) in HEROES.iter().zip(faces) {
            assert_eq!(offset, hero as usize as f32 * 144.);
            settings.open = true;
            assert_eq!(
                panel(&mut settings, size, click(x + w * 0.5, y + h * 0.5)),
                Action::None
            );
            assert_eq!(settings.pending_hero.take(), Some(hero));
            assert!(!settings.open);
        }
    }
}

#[test]
fn mouse_drag_persists_on_release_and_not_on_each_sample() {
    let path = temp_file("mix.json");
    let mut s = Settings {
        open: true,
        path: Some(path.clone()),
        ..Default::default()
    };
    let size = [428. + 20., 336. + 16.];
    let begin = UiInput {
        held: true,
        ..click(129., 109.)
    };
    panel(&mut s, size, begin);
    assert_eq!(s.levels.music, 0);
    assert!(!path.exists());
    panel(
        &mut s,
        size,
        UiInput {
            held: true,
            pointer: Some([246., 152.]),
            ..Default::default()
        },
    );
    assert_eq!(s.levels.music, 50);
    assert_eq!(s.levels.effects, 100);
    assert!(!path.exists());
    panel(
        &mut s,
        size,
        UiInput {
            pointer: Some([246., 252.]),
            ..Default::default()
        },
    );
    assert_eq!(Levels::read(&path), Some(s.levels));
    // Navigation and a held left key do not move the roster behind the panel.
    panel(
        &mut s,
        size,
        UiInput {
            down: true,
            left: true,
            ..Default::default()
        },
    );
    assert_eq!(
        s.levels,
        Levels {
            master: 100,
            music: 50,
            effects: 95
        }
    );
    assert_eq!(Levels::read(&path), Some(s.levels));
    panel(&mut s, size, click(351., 179.));
    assert_eq!(Levels::read(&path), Some(Levels::default()));
    fs::write(&path, "{").unwrap();
    assert_eq!(Levels::read(&path), None);
    fs::write(&path, br#"{"music":101}"#).unwrap();
    assert_eq!(Levels::read(&path), None);
    fs::write(&path, br#"{"effects":10}"#).unwrap();
    assert_eq!(
        Levels::read(&path),
        Some(Levels {
            effects: 10,
            ..Default::default()
        })
    );
    fs::remove_file(path).unwrap();
}

/// Render real samples through Susuki, with no audio device. A low constant
/// test clip makes the effect bus measurable without relying on a given cue.
#[test]
fn music_and_live_effects_have_independent_gains_under_master_and_quick_mute() {
    let mut sound = Sound::default();
    sound.record();
    let mut s = Settings::default();
    let clip: Clip = vec![0.06; RATE as usize * 4].into();
    let mut segment = |music, fx, master, toggle, reel, play| {
        s.levels = Levels {
            master,
            music,
            effects: fx,
        };
        s.toggle_mute = toggle;
        for i in 0..24 {
            s.mix(&mut sound, true, reel, false, false);
            if play && i == 0 {
                sound.play(&clip, 1., 0., 1.);
            }
            sound.tick(1. / 60.);
            sound.advance(1. / 60.);
        }
    };
    segment(100, 0, 100, false, false, false);
    segment(0, 0, 100, false, false, false);
    segment(0, 100, 100, false, false, true);
    segment(0, 50, 100, false, false, false);
    segment(0, 0, 100, false, false, false);
    segment(100, 0, 100, false, false, false);
    segment(100, 100, 0, false, false, false);
    segment(100, 100, 100, true, false, false);
    segment(100, 100, 100, true, true, false);
    segment(100, 100, 100, false, false, false);
    let path = temp_file("buses.wav");
    sound.save(&path).unwrap();
    let file = fs::read(&path).unwrap();
    fs::remove_file(path).unwrap();
    let samples: Vec<_> = file[44..]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&pair| i16::from_le_bytes(pair) as f32 / 32768.)
        .collect();
    let peak: Vec<_> = samples
        .as_chunks::<{ 2 * 24 * 735 }>()
        .0
        .iter()
        .map(|part| {
            part[2 * 16 * 735..]
                .iter()
                .map(|x| x.abs())
                .fold(0., f32::max)
        })
        .collect();
    assert_eq!(peak.len(), 10);
    for i in [0, 2, 3, 5, 9] {
        assert!(peak[i] > 0.005, "{peak:?}");
    }
    for i in [1, 4, 6, 7, 8] {
        assert!(peak[i] < 0.0001, "{peak:?}");
    }
    assert!((peak[3] / peak[2] - 0.5).abs() < 0.02, "{peak:?}");
}

#[test]
fn read_only_preferences_do_not_block_volume_or_closing_the_menu() {
    let file = temp_file("occupied");
    fs::write(&file, b"test").unwrap();
    let mut s = Settings {
        path: Some(file.join("audio.json")),
        open: true,
        ..Default::default()
    };
    panel(
        &mut s,
        [800., 450.],
        UiInput {
            left: true,
            ..Default::default()
        },
    );
    assert!(s.failed);
    assert_eq!(s.levels.master, 95);
    s.close();
    assert!(!s.open);
    assert_eq!(fs::read(&file).unwrap(), b"test");
    fs::remove_file(file).unwrap();
}

#[test]
fn the_host_can_return_the_whole_group_without_closing_the_room() {
    for (size, y) in [([320., 180.], 162.), ([640., 360.], 318.)] {
        for hosting in [true, false] {
            let mut view = Settings {
                open: true,
                ..Default::default()
            };
            let mut ui = Ui::default();
            ui.clear(size);
            let ctx = Context {
                online: true,
                hosting,
                ..PLAYING
            };
            let picked = view.panel(&mut ui, &click(size[0] * 0.5, y), ctx);
            assert_eq!(picked, if hosting { Action::Lobby } else { Action::None });
            assert_ne!(view.open, hosting);
        }
    }
}

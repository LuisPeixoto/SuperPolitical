//! Scenes written by the player or by a stranger. They are only data: no code, limits on everything, and the same reader that finds the mistakes of the
//! book of the game. A pack is known by the print of its text, so that two games with two packs never mix, and a saved game carries its own.

use std::collections::BTreeMap;
use std::sync::{PoisonError, RwLock};

use sp_core::codec::Fingerprint;

use crate::book::{Book, Effect, Scene, book};

/// Text of one pack, and how many a game can have.
pub const LARGEST: usize = 200 * 1024;
pub const MOST: usize = 12;
const SCENES: usize = 200;

static PACKS: RwLock<BTreeMap<String, &'static Book>> = RwLock::new(BTreeMap::new());

/// The print of a pack, which begins the name of each of its scenes.
pub fn tag(text: &str) -> String {
    let print = Fingerprint::of(text.as_bytes());
    let short: String = print.0.iter().take(8).map(|byte| format!("{byte:02x}")).collect();
    format!("x{short}")
}

/// Numbers of a stranger that would break the sums of a world.
fn wild(effect: &Effect) -> bool {
    match effect {
        Effect::Trust { by, .. }
        | Effect::Respect { by, .. }
        | Effect::Fear { by, .. }
        | Effect::Owe { by, .. }
        | Effect::Tie { by, .. }
        | Effect::Group { by, .. }
        | Effect::Delegates { by }
        | Effect::Heard { by }
        | Effect::Heat { by } => !(-100..=100).contains(by),
        Effect::Health { by } => !(-400..=400).contains(by),
        Effect::Strength { by }
        | Effect::Fame { by }
        | Effect::Tired { by }
        | Effect::Peace { by }
        | Effect::Family { by }
        | Effect::Head { by }
        | Effect::Tension { by } => !(-100..=100).contains(by),
        Effect::Money { by } => !(-1_000_000..=1_000_000).contains(by),
        Effect::Later { days, .. } => days.0 < 0 || days.1 > 20_000 || days.1 < days.0,
        Effect::Promise { days, .. } => !(1..=20_000).contains(days),
        _ => false,
    }
}

fn all_effects(scene: &Scene) -> impl Iterator<Item = &Effect> {
    let missed = scene.missed.iter().flat_map(|missed| &missed.effects);
    scene.beats.values().flat_map(|beat| &beat.choices).flat_map(|choice| &choice.effects).chain(missed)
}

/// Reads a pack, and answers with its tag or with everything that is wrong with it. It can be read many times.
pub fn install(text: &str) -> Result<String, Vec<String>> {
    if text.len() > LARGEST {
        return Err(vec!["the pack is too large".into()]);
    }
    let tag = tag(text);
    if PACKS.read().unwrap_or_else(PoisonError::into_inner).contains_key(&tag) {
        return Ok(tag);
    }
    let mut scenes: Vec<Scene> = serde_json::from_str(text).map_err(|why| vec![why.to_string()])?;
    if scenes.is_empty() || scenes.len() > SCENES {
        return Err(vec![format!("a pack has from 1 to {SCENES} scenes")]);
    }
    let own: Vec<String> = scenes.iter().map(|scene| scene.id.clone()).collect();
    if let Some(id) = own.iter().find(|id| {
        id.is_empty()
            || id.len() > 40
            || !id.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    }) {
        return Err(vec![format!("\"{id}\" is not a name for a scene")]);
    }
    let named = |id: &str| format!("{tag}-{id}");
    for scene in &mut scenes {
        if let Some(at) = all_effects(scene).position(wild) {
            return Err(vec![format!("{}: a number of its effect {} is too large", scene.id, at + 1)]);
        }
        scene.id = named(&scene.id);
        let effects =
            scene.beats.values_mut().flat_map(|beat| &mut beat.choices).flat_map(|choice| &mut choice.effects);
        for effect in effects.chain(scene.missed.iter_mut().flat_map(|missed| &mut missed.effects)) {
            if let Effect::Later { scene: next, .. } = effect
                && own.contains(next)
            {
                *next = named(next);
            }
        }
    }
    // A pack can call the scenes of the game and wait for its marks, so both are read together.
    let mut together = book().all().to_vec();
    together.extend(scenes.iter().cloned());
    together.sort_by(|a, b| a.id.cmp(&b.id));
    let faults: Vec<String> =
        Book { scenes: together }.faults().into_iter().filter(|fault| fault.starts_with(&tag)).collect();
    if !faults.is_empty() {
        return Err(faults.into_iter().map(|fault| fault[tag.len() + 1..].to_owned()).collect());
    }
    scenes.sort_by(|a, b| a.id.cmp(&b.id));
    // It stays for as long as the program does, as the book itself. There are few, and each one is small.
    let book: &'static Book = Box::leak(Box::new(Book { scenes }));
    PACKS.write().unwrap_or_else(PoisonError::into_inner).insert(tag.clone(), book);
    Ok(tag)
}

/// The scenes of a pack that was read before.
pub fn pack(tag: &str) -> Option<&'static Book> {
    PACKS.read().unwrap_or_else(PoisonError::into_inner).get(tag).copied()
}

/// A scene of the game or of any pack.
pub(crate) fn elsewhere(id: &str) -> Option<&'static Scene> {
    let (tag, _) = id.split_once('-').filter(|(tag, _)| tag.len() == 17 && tag.starts_with('x'))?;
    pack(tag)?.own(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(money: i64, next: &str) -> String {
        format!(
            r#"[{{"id":"goat","slot":"morning","set":"gate","title":{{"pt":"A cabra","en":"The goat"}},"teaser":{{"pt":"Uma cabra no portão.","en":"A goat at the gate."}},
            "cast":[{{"as":"aide","key":"aide"}}],"weight":10,"pull":1,"beats":{{"start":{{"lines":[{{"who":"aide","pt":"É uma cabra.","en":"It is a goat."}}],
            "choices":[{{"pt":"Deixar entrar","en":"Let it in","do":[{{"do":"money","by":{money}}},{{"do":"later","scene":"{next}","days":[1,2]}}]}},{{"pt":"Fechar","en":"Close"}}]}}}}}}]"#
        )
    }

    #[test]
    fn a_pack_of_a_stranger_is_read_with_care() {
        let good = install(&text(10, "goat")).unwrap();
        assert_eq!(install(&text(10, "goat")).unwrap(), good, "it can be read again");
        assert!(book().scene(&format!("{good}-goat")).is_some());
        assert!(book().scene("goat").is_none(), "it never takes the name of a scene of the game");
        assert!(install(&text(i64::MAX, "goat")).unwrap_err()[0].contains("too large"));
        assert!(install(&text(10, "nowhere")).unwrap_err()[0].contains("does not exist"));
        assert!(install("[]").is_err() && install("{").is_err() && install(&" ".repeat(LARGEST + 1)).is_err());
        assert!(install(&text(1, "goat").replace("\"gate\"", "\"moon\"")).unwrap_err()[0].contains("no picture"));
    }
}

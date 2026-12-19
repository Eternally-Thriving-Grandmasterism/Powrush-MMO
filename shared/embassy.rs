//! Embassy seat / eligibility after Proof Pack (CREDIT_RESERVE · H-2026-09-11-D3)
//!
//! Still-frame: Proof Pack unlocked → embassy lamp live → E Request seat →
//! seated with blueprints. Civic end of the manufacture chain — eligibility
//! after proof, not Online lobby, Market stall, gold, or +DPS.
//! One local seat. Lamp waits on the pack. Contact: info@Rathor.ai

use serde::{Deserialize, Serialize};

use crate::fabricator::{ProofPack, Recipe};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct BlueprintBook {
    pub entries: Vec<Recipe>,
}

impl BlueprintBook {
    pub fn from_pack(pack: &ProofPack) -> Self {
        let mut entries = Vec::new();
        if pack.repair {
            entries.push(Recipe::MendSpool);
        }
        if pack.logi {
            entries.push(Recipe::LaneCrate);
        }
        Self { entries }
    }

    /// Civic eligibility book after manufacture proof — not a Market catalog.
    pub fn line(&self) -> String {
        if self.entries.is_empty() {
            "Blueprints · none yet · civic book waits on Proof Pack".into()
        } else {
            let names: Vec<_> = self.entries.iter().map(|r| r.label()).collect();
            format!(
                "Blueprints · civic eligibility · {}",
                names.join(" + ")
            )
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Embassy {
    pub lamp_live: bool,
    pub seated: bool,
    pub book: BlueprintBook,
    pub last_line: String,
}

/// Embassy copy is civic eligibility after manufacture proof — never gold /
/// Market / sell / price / ticker / DPS / kill / Online.
pub fn embassy_copy_is_honest(s: &str) -> bool {
    let low = s.to_lowercase();
    !low.contains("gold")
        && !low.contains("market")
        && !low.contains("price")
        && !low.contains("sell")
        && !low.contains("ticker")
        && !low.contains("dps")
        && !low.contains("damage")
        && !low.contains("kill")
        && !low.contains("online")
}

impl Embassy {
    pub fn ensure_lamp(&mut self, pack: &ProofPack) {
        if !pack.unlocked() {
            return;
        }
        self.lamp_live = true;
        self.book = BlueprintBook::from_pack(pack);
        if self.last_line.is_empty() {
            self.last_line =
                "Embassy lamp · E Request seat · civic after manufacture proof".into();
        }
    }

    pub fn request_seat(&mut self) -> &'static str {
        if !self.lamp_live {
            return "idle";
        }
        if self.seated {
            return "idle";
        }
        self.seated = true;
        self.last_line = format!(
            "Seated — one embassy seat · civic eligibility · {}",
            self.book.line()
        );
        "seated"
    }

    pub fn slab_line(&self) -> String {
        if !self.lamp_live {
            return "Embassy lamp waits on the Proof Pack · civic seat after manufacture"
                .into();
        }
        if self.seated {
            return self.last_line.clone();
        }
        self.last_line.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fabricator::Fabricator;

    fn unlocked_pack() -> ProofPack {
        let mut fab = Fabricator::default();
        fab.craft_next();
        fab.craft_next();
        fab.craft_next();
        assert!(fab.pack.unlocked());
        fab.pack
    }

    #[test]
    fn pack_unlocks_blueprints_and_seat() {
        let pack = unlocked_pack();
        let mut e = Embassy::default();
        e.ensure_lamp(&pack);
        assert!(e.lamp_live);
        assert_eq!(e.book.entries.len(), 2);
        assert!(e.last_line.contains("civic after manufacture proof"));
        assert_eq!(e.request_seat(), "seated");
        assert!(e.seated);
        assert!(e.last_line.contains("civic eligibility"));
        assert!(e.last_line.contains("MendSpool"));
        assert!(e.last_line.contains("LaneCrate"));
        assert_eq!(e.request_seat(), "idle", "one seat only");
        assert!(embassy_copy_is_honest(&e.last_line));
        assert!(embassy_copy_is_honest(&e.slab_line()));
        assert!(embassy_copy_is_honest(&e.book.line()));
    }

    #[test]
    fn no_seat_before_pack() {
        let mut e = Embassy::default();
        e.ensure_lamp(&ProofPack::default());
        assert!(!e.lamp_live);
        assert_eq!(e.request_seat(), "idle");
        let wait = e.slab_line();
        assert!(wait.contains("waits on the Proof Pack"));
        assert!(wait.contains("civic seat after manufacture"));
        assert!(embassy_copy_is_honest(&wait));
    }

    /// Still-frame: Proof Pack → lamp → Request seat → seated with blueprints
    /// as civic eligibility — never gold / Market / Online / DPS.
    #[test]
    fn embassy_seat_refuses_gold_market_online_dps() {
        let pack = unlocked_pack();
        let mut e = Embassy::default();
        let mut samples: Vec<String> = vec![
            BlueprintBook::default().line(),
            e.slab_line(),
        ];

        e.ensure_lamp(&pack);
        samples.push(e.last_line.clone());
        samples.push(e.slab_line());
        samples.push(e.book.line());
        assert!(e.book.line().contains("civic eligibility"));
        assert!(e.last_line.contains("Request seat"));

        assert_eq!(e.request_seat(), "seated");
        samples.push(e.last_line.clone());
        samples.push(e.slab_line());
        samples.push(e.book.line());

        assert!(e.seated);
        assert!(e.last_line.contains("one embassy seat"));
        assert!(e.last_line.contains("civic eligibility"));
        assert!(e.slab_line().contains("civic eligibility"));

        for sample in &samples {
            let low = sample.to_lowercase();
            assert!(!low.contains("gold"), "got {sample}");
            assert!(!low.contains("market"), "got {sample}");
            assert!(!low.contains("price"), "got {sample}");
            assert!(!low.contains("sell"), "got {sample}");
            assert!(!low.contains("ticker"), "got {sample}");
            assert!(!low.contains("dps"), "got {sample}");
            assert!(!low.contains("damage"), "got {sample}");
            assert!(!low.contains("kill"), "got {sample}");
            assert!(!low.contains("online"), "got {sample}");
            assert!(embassy_copy_is_honest(sample), "got {sample}");
        }
    }

    #[test]
    fn seat_is_civic_eligibility_not_lobby() {
        let pack = unlocked_pack();
        let mut e = Embassy::default();
        e.ensure_lamp(&pack);
        let lamp = e.slab_line();
        assert!(lamp.contains("civic after manufacture proof"), "got {lamp}");
        e.request_seat();
        let seated = e.slab_line();
        assert!(seated.contains("civic eligibility"), "got {seated}");
        assert!(e.book.line().contains("civic eligibility"));
        assert!(!lamp.to_lowercase().contains("online"));
        assert!(!seated.to_lowercase().contains("lobby"));
    }

    // EMBASSY-SEAT-EDGE-TESTS-1 (Lane B, tests only): the book for every pack, exact shipped lines, the lamp gate,
    // one seat, the slab's gate order, every refused word and the save shape. Copy is pinned, never changed.

    const EM_LAMP: &str = "Embassy lamp · E Request seat · civic after manufacture proof";
    const EM_WAIT: &str = "Embassy lamp waits on the Proof Pack · civic seat after manufacture";
    const EM_BOTH: &str = "Blueprints · civic eligibility · MendSpool + LaneCrate";

    fn em_pack(repair: bool, logi: bool) -> ProofPack { ProofPack { repair, logi } }

    #[test]
    fn em1_the_book_follows_each_pack_half_in_order() {
        let cases = [((false, false), vec![]), ((true, false), vec![Recipe::MendSpool]), ((false, true), vec![Recipe::LaneCrate]), ((true, true), vec![Recipe::MendSpool, Recipe::LaneCrate])];
        for ((r, l), want) in cases {
            assert_eq!(BlueprintBook::from_pack(&em_pack(r, l)).entries, want, "repair {r} logi {l}: never Tend Hook");
        }
        assert_eq!(BlueprintBook::default().line(), "Blueprints · none yet · civic book waits on Proof Pack");
        assert_eq!(BlueprintBook::from_pack(&em_pack(true, false)).line(), "Blueprints · civic eligibility · MendSpool", "one entry has no joiner");
        assert_eq!(BlueprintBook::from_pack(&em_pack(true, true)).line(), EM_BOTH);
        let three = BlueprintBook { entries: vec![Recipe::LaneCrate, Recipe::TendHook, Recipe::MendSpool] };
        assert_eq!(three.line(), "Blueprints · civic eligibility · LaneCrate + Tend Hook + MendSpool", "entries keep their order and labels");
    }

    #[test]
    fn em2_the_lamp_needs_the_whole_pack_and_keeps_a_line_it_already_has() {
        for (r, l) in [(false, false), (true, false), (false, true)] {
            let before = Embassy { book: BlueprintBook { entries: vec![Recipe::TendHook] }, last_line: "kept".into(), ..Default::default() };
            let mut e = before.clone();
            e.ensure_lamp(&em_pack(r, l));
            assert_eq!(e, before, "repair {r} logi {l}: half a pack changes nothing");
        }
        let mut e = Embassy { book: BlueprintBook { entries: vec![Recipe::TendHook] }, ..Default::default() };
        e.ensure_lamp(&em_pack(true, true));
        assert_eq!(e, Embassy { lamp_live: true, seated: false, book: BlueprintBook::from_pack(&em_pack(true, true)), last_line: EM_LAMP.into() }, "a stale book is replaced");
        assert_eq!(e.request_seat(), "seated");
        let seated = e.clone();
        e.ensure_lamp(&em_pack(true, true));
        assert_eq!(e, seated, "re-lighting keeps the seat and the seated line");
        e.ensure_lamp(&em_pack(false, false));
        assert_eq!(e, seated, "a later locked pack does not put the lamp out");
    }

    #[test]
    fn em3_one_seat_with_the_exact_seated_line() {
        let mut e = Embassy::default();
        assert_eq!(e.request_seat(), "idle");
        assert_eq!(e, Embassy::default(), "no lamp: nothing moves");
        e.ensure_lamp(&em_pack(true, true));
        assert_eq!(e.request_seat(), "seated");
        let line = format!("Seated — one embassy seat · civic eligibility · {EM_BOTH}");
        assert_eq!((e.seated, e.last_line.as_str()), (true, line.as_str()));
        for _ in 0..3 {
            assert_eq!(e.request_seat(), "idle", "one seat only");
            assert_eq!(e.last_line, line, "a refused request leaves the line");
        }
        let mut bare = Embassy { lamp_live: true, ..Default::default() };
        assert_eq!(bare.request_seat(), "seated");
        assert_eq!(bare.last_line, "Seated — one embassy seat · civic eligibility · Blueprints · none yet · civic book waits on Proof Pack", "a lamp with an empty book still seats");
    }

    #[test]
    fn em4_the_slab_checks_the_lamp_first() {
        let dark = Embassy { seated: true, last_line: "Seated — stale".into(), ..Default::default() };
        assert_eq!(dark.slab_line(), EM_WAIT, "no lamp reads the wait line, whatever else is set");
        let mut e = Embassy::default();
        e.ensure_lamp(&em_pack(true, true));
        assert_eq!(e.slab_line(), EM_LAMP);
        e.request_seat();
        assert_eq!(e.slab_line(), e.last_line);
        assert_eq!(Embassy { lamp_live: true, ..Default::default() }.slab_line(), "", "a lit lamp with no line reads empty (current behaviour)");
    }

    #[test]
    fn em5_every_refused_word_is_refused_in_any_case_and_inside_words() {
        for w in ["gold", "market", "price", "sell", "ticker", "dps", "damage", "kill", "online"] {
            let upper = w.to_uppercase();
            let title = format!("{}{}", &upper[..1], &w[1..]);
            for s in [w.to_string(), upper.clone(), title, format!("civic · {upper} · seat")] {
                assert!(!embassy_copy_is_honest(&s), "{s}");
            }
        }
        for s in ["golden lamp", "reseller", "skill", "Offline / Online", "MARKETS"] {
            assert!(!embassy_copy_is_honest(s), "substring match: {s}");
        }
        for s in ["", "civic eligibility", EM_LAMP, EM_WAIT, EM_BOTH, "Blueprints · civic eligibility · LaneCrate + Tend Hook + MendSpool"] {
            assert!(embassy_copy_is_honest(s), "{s}");
        }
    }

    #[test]
    fn em6_save_shape_round_trips_and_every_field_is_required() {
        let mut e = Embassy::default();
        e.ensure_lamp(&em_pack(true, true));
        e.request_seat();
        let v = serde_json::to_value(&e).unwrap();
        assert_eq!(serde_json::from_value::<Embassy>(v.clone()).unwrap(), e);
        assert_eq!(v["book"]["entries"], serde_json::json!(["MendSpool", "LaneCrate"]));
        for k in ["lamp_live", "seated", "book", "last_line"] {
            let mut cut = v.clone();
            cut.as_object_mut().unwrap().remove(k);
            assert!(serde_json::from_value::<Embassy>(cut).is_err(), "{k} is required");
        }
        assert_eq!(Embassy::default(), Embassy { lamp_live: false, seated: false, book: BlueprintBook { entries: vec![] }, last_line: String::new() });
    }
}

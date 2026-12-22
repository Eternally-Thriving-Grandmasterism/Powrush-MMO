//! Co-op Voice — Slice 4 (v23.2.8)
//!
//! Quorum card on the beacon. Flat org votes in-world, not only Discord.
//! Local graph. Live multi-seat AOI waits on the parked server.
//! Contact: info@Rathor.ai

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VoiceTopic {
    Reserve,
    War,
    Flag,
}

impl VoiceTopic {
    pub fn label(self) -> &'static str {
        match self {
            VoiceTopic::Reserve => "reserve",
            VoiceTopic::War => "war",
            VoiceTopic::Flag => "flag",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuorumCard {
    pub topic: VoiceTopic,
    pub motion: String,
    pub aye: u8,
    pub nay: u8,
    pub seats: u8,
    pub voters: Vec<String>,
    pub settled: Option<bool>,
}

impl QuorumCard {
    pub fn tutorial() -> Self {
        Self {
            topic: VoiceTopic::Reserve,
            motion: "Open the depot to the lane".into(),
            aye: 0,
            nay: 0,
            seats: 1,
            voters: Vec::new(),
            settled: None,
        }
    }

    pub fn needed(&self) -> u8 {
        (self.seats / 2) + 1
    }

    pub fn vote(&mut self, who: &str, aye: bool) -> &'static str {
        if self.settled.is_some() {
            return "idle";
        }
        if self.voters.iter().any(|v| v == who) {
            return "already";
        }
        self.voters.push(who.to_string());
        if aye {
            self.aye = self.aye.saturating_add(1);
        } else {
            self.nay = self.nay.saturating_add(1);
        }
        if self.aye >= self.needed() {
            self.settled = Some(true);
            return "carried";
        }
        if self.nay >= self.needed() {
            self.settled = Some(false);
            return "failed";
        }
        if aye {
            "aye"
        } else {
            "nay"
        }
    }

    pub fn line(&self) -> String {
        match self.settled {
            Some(true) => format!("Carried · {} — {}", self.topic.label(), self.motion),
            Some(false) => format!("Failed · {} — {}", self.topic.label(), self.motion),
            None => format!(
                "Voice · {} — {} · E aye · 2 nay · {}/{} seats",
                self.topic.label(),
                self.motion,
                self.voters.len(),
                self.seats
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct CoopVoice {
    pub cards: Vec<QuorumCard>,
    pub last_line: String,
}

impl CoopVoice {
    pub fn ensure_tutorial(&mut self) {
        if self.cards.is_empty() {
            self.cards.push(QuorumCard::tutorial());
            self.last_line = "Beacon live — a Voice card waits".into();
        }
    }

    pub fn open_card(&self) -> Option<&QuorumCard> {
        self.cards.iter().find(|c| c.settled.is_none())
    }

    pub fn open_card_mut(&mut self) -> Option<&mut QuorumCard> {
        self.cards.iter_mut().find(|c| c.settled.is_none())
    }

    pub fn vote_local(&mut self, aye: bool) -> &'static str {
        let Some(card) = self.open_card_mut() else {
            self.last_line = "No Voice card on the beacon".into();
            return "idle";
        };
        let step = card.vote("local", aye);
        self.last_line = card.line();
        step
    }

    pub fn sash_line(&self) -> String {
        if let Some(card) = self.open_card() {
            card.line()
        } else if let Some(last) = self.cards.last() {
            last.line()
        } else {
            "G Voice · no card yet".into()
        }
    }

    pub fn beacon_line(&self) -> String {
        self.sash_line()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_seat_aye_carries() {
        let mut v = CoopVoice::default();
        v.ensure_tutorial();
        assert_eq!(v.vote_local(true), "carried");
        assert_eq!(v.open_card(), None);
        assert!(v.last_line.contains("Carried"));
        assert!(v.cards[0].settled == Some(true));
    }

    #[test]
    fn nay_fails_the_motion() {
        let mut v = CoopVoice::default();
        v.ensure_tutorial();
        assert_eq!(v.vote_local(false), "failed");
        assert_eq!(v.cards[0].settled, Some(false));
    }

    #[test]
    fn cannot_double_vote() {
        let mut card = QuorumCard {
            topic: VoiceTopic::Flag,
            motion: "Raise the yard flag".into(),
            aye: 0,
            nay: 0,
            seats: 3,
            voters: Vec::new(),
            settled: None,
        };
        assert_eq!(card.vote("a", true), "aye");
        assert_eq!(card.vote("a", true), "already");
        assert_eq!(card.aye, 1);
    }

    #[test]
    fn no_card_is_idle() {
        let mut v = CoopVoice::default();
        assert_eq!(v.vote_local(true), "idle");
    }

    // COOP-VOICE-QUORUM-TESTS-1: quorum size, settle, open-card and line fallbacks.
    // Tests only. cvq9/cvq10 pin two design gaps as they are today (questions for
    // the councils, not decisions).

    fn card(seats: u8, motion: &str) -> QuorumCard {
        QuorumCard {
            topic: VoiceTopic::War,
            motion: motion.into(),
            aye: 0,
            nay: 0,
            seats,
            voters: Vec::new(),
            settled: None,
        }
    }

    #[test]
    fn cvq1_needed_is_a_strict_majority_of_seats() {
        for (seats, needed) in [(0u8, 1u8), (1, 1), (2, 2), (3, 2), (4, 3), (5, 3), (254, 128), (255, 128)] {
            assert_eq!(card(seats, "m").needed(), needed, "seats {seats}");
        }
        assert_eq!(QuorumCard::tutorial().needed(), 1);
    }

    #[test]
    fn cvq2_three_seats_carry_and_fail_on_the_second_matching_vote() {
        let mut c = card(3, "m");
        assert_eq!(c.vote("a", true), "aye");
        assert_eq!(c.vote("b", false), "nay");
        assert_eq!(c.settled, None);
        assert_eq!(c.vote("c", true), "carried");
        assert_eq!(c.settled, Some(true));
        assert_eq!((c.aye, c.nay), (2, 1));

        let mut f = card(3, "m");
        assert_eq!(f.vote("a", false), "nay");
        assert_eq!(f.vote("b", false), "failed");
        assert_eq!(f.settled, Some(false));
    }

    #[test]
    fn cvq3_zero_seat_card_settles_on_the_first_vote() {
        let mut c = card(0, "m");
        assert_eq!(c.vote("a", true), "carried");
        let mut f = card(0, "m");
        assert_eq!(f.vote("a", false), "failed");
    }

    #[test]
    fn cvq4_votes_after_settle_are_ignored() {
        let mut c = card(1, "m");
        assert_eq!(c.vote("a", true), "carried");
        let after = c.clone();
        assert_eq!(c.vote("b", false), "idle");
        assert_eq!(c.vote("a", true), "idle", "idle wins over already");
        assert_eq!(c, after, "a settled card does not change");
    }

    #[test]
    fn cvq5_255_seats_need_128_and_counters_do_not_overflow() {
        let mut c = card(255, "m");
        for i in 0..127 {
            assert_eq!(c.vote(&format!("s{i}"), true), "aye");
        }
        assert_eq!(c.settled, None);
        assert_eq!(c.vote("s127", true), "carried");
        assert_eq!(c.aye, 128);
        // A full nay side on another card: 127 nays stay open, the 128th fails it.
        let mut f = card(255, "m");
        for i in 0..127 {
            f.vote(&format!("s{i}"), false);
        }
        assert_eq!(f.settled, None);
        assert_eq!(f.vote("s127", false), "failed");
        // Counters saturate rather than wrap (reachable only through a hand-built card).
        let mut sat = card(255, "m");
        sat.aye = u8::MAX - 1;
        sat.nay = u8::MAX;
        sat.vote("x", false);
        assert_eq!(sat.nay, u8::MAX);
    }

    #[test]
    fn cvq6_open_card_skips_settled_cards() {
        let mut v = CoopVoice::default();
        v.cards.push(card(1, "first"));
        v.cards.push(card(1, "second"));
        v.cards.push(card(1, "third"));
        assert_eq!(v.open_card().unwrap().motion, "first");
        assert_eq!(v.vote_local(true), "carried");
        assert_eq!(v.open_card().unwrap().motion, "second");
        assert_eq!(v.vote_local(false), "failed");
        assert_eq!(v.open_card().unwrap().motion, "third");
        assert_eq!(v.open_card_mut().unwrap().motion, "third");
        assert_eq!(v.vote_local(true), "carried");
        assert_eq!(v.open_card(), None);
        assert!(v.open_card_mut().is_none());
        assert_eq!(v.vote_local(true), "idle");
        assert_eq!(v.last_line, "No Voice card on the beacon");
        assert_eq!(
            v.cards.iter().map(|c| c.settled).collect::<Vec<_>>(),
            [Some(true), Some(false), Some(true)]
        );
    }

    #[test]
    fn cvq7_sash_and_beacon_line_fallbacks() {
        let mut v = CoopVoice::default();
        assert_eq!(v.sash_line(), "G Voice · no card yet");
        assert_eq!(v.beacon_line(), v.sash_line());
        v.cards.push(card(1, "first"));
        v.cards.push(card(3, "second"));
        // Open card wins: the first unsettled one.
        assert_eq!(v.sash_line(), v.cards[0].line());
        v.vote_local(true); // settles "first"
        assert_eq!(v.sash_line(), v.cards[1].line(), "the next open card, not the settled one");
        v.cards[1].settled = Some(false);
        // No open card: the last card's line.
        assert_eq!(v.sash_line(), v.cards[1].line());
        assert!(v.sash_line().starts_with("Failed · war — second"));
        assert_eq!(v.beacon_line(), v.sash_line());
    }

    #[test]
    fn cvq8_vote_local_is_one_seat_and_ensure_tutorial_is_idempotent() {
        let mut v = CoopVoice::default();
        v.cards.push(card(3, "m"));
        v.ensure_tutorial();
        assert_eq!(v.cards.len(), 1, "an existing card is not replaced by the tutorial");
        assert_eq!(v.last_line, "");
        assert_eq!(v.vote_local(true), "aye");
        assert_eq!(v.vote_local(false), "already", "the local seat votes once per card");
        assert_eq!(v.cards[0].voters, ["local"]);
        assert_eq!(v.last_line, v.cards[0].line());

        let mut t = CoopVoice::default();
        t.ensure_tutorial();
        t.ensure_tutorial();
        assert_eq!(t.cards.len(), 1);
        assert_eq!(t.last_line, "Beacon live — a Voice card waits");
    }

    #[test]
    fn cvq9_design_gap_two_seat_split_never_settles() {
        // QUESTION for the councils: with 2 seats, 1 aye + 1 nay leaves the card open
        // for good (needed = 2, and both seats have voted). Pinned as today, not decided.
        let mut c = card(2, "m");
        assert_eq!(c.vote("a", true), "aye");
        assert_eq!(c.vote("b", false), "nay");
        assert_eq!(c.settled, None);
        assert_eq!(c.vote("a", false), "already");
        assert_eq!(c.vote("b", true), "already");
        assert_eq!(c.settled, None, "both seats voted and the card is still open");
        assert!(c.line().ends_with("2/2 seats"));
    }

    #[test]
    fn cvq10_design_gap_voters_are_not_capped_at_seats() {
        // QUESTION for the councils: nothing caps voters at the seat count, so a third
        // voter on a 2-seat card is accepted and here settles the split. Pinned as today.
        let mut c = card(2, "m");
        c.vote("a", true);
        c.vote("b", false);
        assert_eq!(c.vote("c", true), "carried");
        assert_eq!(c.voters.len(), 3);
        assert_eq!(c.settled, Some(true));
        let mut open = card(2, "m");
        open.vote("a", true);
        open.vote("b", false);
        open.vote("c", false);
        assert_eq!(open.settled, Some(false));
        let mut wide = card(5, "m");
        for who in ["a", "b", "c", "d"] {
            wide.vote(who, who < "c"); // 2 aye, 2 nay, still open
        }
        assert_eq!(wide.settled, None);
        assert_eq!(wide.voters.len(), 4);
        wide.voters.extend(["e".to_string(), "f".to_string()]);
        assert!(wide.line().ends_with("6/5 seats"), "the line shows more voters than seats");
    }

    #[test]
    fn cvq11_line_formats_and_serde_round_trip() {
        let mut c = card(3, "Raise the yard flag");
        c.topic = VoiceTopic::Flag;
        assert_eq!(c.line(), "Voice · flag — Raise the yard flag · E aye · 2 nay · 0/3 seats");
        c.vote("a", true);
        assert!(c.line().ends_with("1/3 seats"));
        c.vote("b", true);
        assert_eq!(c.line(), "Carried · flag — Raise the yard flag");
        for (topic, label) in [(VoiceTopic::Reserve, "reserve"), (VoiceTopic::War, "war"), (VoiceTopic::Flag, "flag")] {
            assert_eq!(topic.label(), label);
        }
        let mut v = CoopVoice::default();
        v.ensure_tutorial();
        v.cards.push(c);
        v.vote_local(false);
        let json = serde_json::to_string(&v).unwrap();
        let back: CoopVoice = serde_json::from_str(&json).unwrap();
        assert_eq!(back, v);
        assert_eq!(serde_json::to_string(&back).unwrap(), json);
    }
}

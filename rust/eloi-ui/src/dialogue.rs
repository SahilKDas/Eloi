//! What Eloi and the human side say, derived from the board so undo stays in sync.
//! Lines are spoken as SAPI XML and must stay free of `<` and `&`.
use crate::{
    brainrot::Gag,
    chess::{ChessTable, Voice, side},
};
use eloi_core::{PieceKind, Player, Variant, rules::MoveKind, rules::opponent};

/// Seconds of thinking before Eloi starts, and keeps, nagging.
const PATIENCE: u64 = 20;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Moment {
    Draw,
    /// Whether the human won.
    Won(bool),
    Paused,
    /// How many times Eloi has already run out of patience this turn.
    Nag(usize),
    Start,
    Check,
    Promotion,
    /// Whether a queen was taken.
    Capture(bool),
    Castle,
    Quiet,
}

impl ChessTable {
    /// The current moment, and whether the human's move caused it.
    fn moment(&self) -> (Moment, bool) {
        if let Some(outcome) = self.outcome() {
            let won = outcome.starts_with(&format!("{:?}", self.human));
            return if outcome == "Draw" {
                (Moment::Draw, false)
            } else {
                (Moment::Won(won), won)
            };
        }
        if self.paused {
            return (Moment::Paused, false);
        }
        let position = self.game.position();
        let nags = self.thinking.as_secs() / PATIENCE;
        if nags > 0 && position.turn == self.human {
            return (Moment::Nag(usize::try_from(nags - 1).unwrap_or(0)), false);
        }
        let (Some(before), Some(mv)) = (
            self.game.position_history().last(),
            self.game.moves().last(),
        ) else {
            return (Moment::Start, false);
        };
        let moment = if position.in_check(position.turn) {
            Moment::Check
        } else if mv.promotion.is_some() {
            Moment::Promotion
        } else if before.is_capture(mv) {
            Moment::Capture(before.at(mv.to).is_some_and(|p| p.kind == PieceKind::Queen))
        } else if matches!(mv.kind, MoveKind::Castle { .. }) {
            Moment::Castle
        } else {
            Moment::Quiet
        };
        (moment, before.turn == self.human)
    }
    /// Rotate through the choices as the game goes on.
    fn pick<T: Copy>(&self, choices: &[T]) -> T {
        choices[self.game.moves().count() / 2 % choices.len()]
    }
    /// Spoken lines in order; `true` marks the human side's own voice.
    pub fn conversation(&self) -> Vec<(bool, &'static str)> {
        let eloi = if self.voice == Voice::Brainrot {
            self.brainrot()
        } else {
            self.dialogue()
        };
        let (moment, yours) = self.moment();
        let line = match moment {
            Moment::Draw => self.pick(&[
                "Fair enough. Good game, Eloi.",
                "I'll take half a point.",
                "So we're both geniuses. Or neither.",
            ]),
            Moment::Won(true) => self.pick(&[
                "Good game, Eloi. Any time you like.",
                "And that is how it's done.",
                "I meant to do every bit of that.",
            ]),
            Moment::Won(false) => self.pick(&[
                "You win this one, Eloi. I'll be back.",
                "My mouse slipped. Several times.",
                "I was going easy on you.",
            ]),
            Moment::Start => "Hi Eloi. Don't go easy on me.",
            _ if !yours => return vec![(false, eloi)],
            Moment::Check => self.pick(&[
                "Check, Eloi!",
                "Watch your king. Check!",
                "Got you. Check.",
                "Run, little king. Check!",
            ]),
            Moment::Promotion => "Say hello to my new piece.",
            Moment::Capture(_) if self.settings.variant == Variant::Antichess => {
                "Fine, I'll take it."
            }
            Moment::Capture(true) => "Your queen is mine!",
            Moment::Capture(false) => self.pick(&[
                "Gotcha!",
                "I'll have that.",
                "One less to worry about.",
                "Finders keepers.",
                "Were you saving that for later?",
            ]),
            Moment::Castle => "Time to get my king to safety.",
            Moment::Quiet | Moment::Paused | Moment::Nag(_) => self.pick(&[
                "Let's see you deal with this.",
                "I have a plan. Probably.",
                "Your turn, Eloi.",
                "I saw this in a film once.",
                "Nothing to see here. Just a normal move.",
                "Trust the process.",
                "I definitely meant to do that.",
            ]),
        };
        if yours && !matches!(moment, Moment::Won(_)) {
            vec![(true, line), (false, eloi)]
        } else {
            vec![(false, eloi), (true, line)]
        }
    }
    /// Brainrot character and sound for the current moment.
    pub fn gag(&self) -> Gag {
        match self.moment() {
            (Moment::Draw | Moment::Won(_) | Moment::Start | Moment::Promotion, _) => Gag::Airhorn,
            (Moment::Paused | Moment::Nag(_), _) => Gag::Snore,
            (Moment::Check, _) => Gag::Bonk,
            (Moment::Capture(true), _) => Gag::Slay,
            (Moment::Capture(false), _) => Gag::Honk,
            (Moment::Castle, _) => Gag::Helicopter,
            (Moment::Quiet, true) => self.pick(&[Gag::Cook, Gag::Boing, Gag::SixSeven]),
            (Moment::Quiet, false) => self.pick(&[Gag::Toot, Gag::Banana]),
        }
    }
    /// Utterly meaningless brainrot points, `[human, Eloi]`.
    pub fn aura(&self) -> [i32; 2] {
        let mut aura = [0; 2];
        let after = self
            .game
            .position_history()
            .skip(1)
            .chain(Some(self.game.position()));
        for ((before, mv), after) in self
            .game
            .position_history()
            .zip(self.game.moves())
            .zip(after)
        {
            let mover = side(before.turn);
            if before.is_capture(mv) {
                aura[mover] += 100;
                aura[1 - mover] -= 50;
            }
            if mv.promotion.is_some() {
                aura[mover] += 500;
            }
            if after.in_check(opponent(before.turn)) {
                aura[mover] += 67;
            }
        }
        [aura[side(self.human)], aura[1 - side(self.human)]]
    }
    /// Eloi's brainrot counterpart to `dialogue`.
    fn brainrot(&self) -> &'static str {
        match self.moment() {
            (Moment::Draw, _) => self.pick(&[
                "A draw? That's so mid. Run it back, chat.",
                "Nobody won. Everybody lost aura.",
            ]),
            (Moment::Won(true), _) => self.pick(&[
                "Bro got me. I'm so cooked. Zero aura.",
                "Nah, my wifi was lagging. Doesn't count.",
                "I've been mogged in front of the whole chat.",
            ]),
            (Moment::Won(false), _) => self.pick(&[
                "Get mogged! Plus one thousand aura. Easy dub!",
                "Another one for the highlight reel. Stay sigma!",
                "Bro got sent straight back to the lobby!",
            ]),
            (Moment::Paused, _) => "Bro went AFK. Chat, is this real?",
            (Moment::Nag(n), _) => [
                "Bro is buffering.",
                "Chat, did he fall asleep?",
                "Hello? It's a chess move, not a tax return.",
                "I've grown a beard waiting. I don't even have a face.",
                "Minus one aura per second, by the way.",
            ][n % 5],
            (Moment::Start, _) => "Yo chat, it's ya boy Eloi! Skibidi chess, let's go!",
            (Moment::Check, true) => self.pick(&[
                "Nah, not the king! That's not very sigma.",
                "Bro is pressing my king. Chill!",
                "Chat, am I cooked?",
                "Emergency! King Honkalonkus is under attack!",
                "That's a violation. I'm calling the horsey police.",
            ]),
            (Moment::Check, false) => self.pick(&[
                "Check! Your king is so cooked.",
                "Check! Minus fifty aura.",
                "Erm, what the sigma? Check!",
                "Bonk! Go to king jail.",
                "Check! Pawnzo Bonkini sends his regards.",
            ]),
            (Moment::Promotion, true) => "That pawn has infinite aura. No way!",
            (Moment::Promotion, false) => "My pawn just hit its glow up. Sigma grindset!",
            (Moment::Capture(true), true) => "Not Queenie Slayatina! She was the main character!",
            (Moment::Capture(true), false) => "Your queen just got unsubscribed. Slay!",
            (Moment::Capture(false), true) => self.pick(&[
                "Bro just fanum taxed my piece!",
                "Nah, that's crazy work.",
                "Minus ten aura. I'm not even mad.",
                "He had a family! They were also pawns.",
                "Put that back. Put it back right now.",
            ]),
            (Moment::Capture(false), false) => self.pick(&[
                "Fanum tax! That's mine now.",
                "Yoink! Caught in four K.",
                "Bro left it free. Ohio behaviour.",
                "Nom nom nom. Crunchy.",
                "Rookerino Yoinkerino strikes again!",
            ]),
            (Moment::Castle, true) => "Bro called an Uber for his king.",
            (Moment::Castle, false) => "Helicopter, helicopter! King has left the building.",
            (Moment::Quiet, true) => self.pick(&[
                "Hold up, let him cook.",
                "Is bro serious right now?",
                "Six seven! Wait, let me think.",
                "Who let him cook?",
                "My last brain cell is loading.",
                "That move was a solid six. Or seven.",
                "Something is burning in the kitchen.",
                "Boing boing boing. Sorry, what?",
                "Let me ask my goldfish.",
            ]),
            (Moment::Quiet, false) => self.pick(&[
                "I'm cooking, chat. Your move.",
                "Only in Ohio do you see that move.",
                "No cap, that move was bussin.",
                "Bananino approves of this move.",
                "Excuse me. That was the horse.",
                "Big brain move. The brain is a banana.",
                "Smell that? That's strategy.",
                "Trust me bro, I'm a computer.",
            ]),
        }
    }
    /// Eloi's ordinary spoken line.
    pub fn dialogue(&self) -> &'static str {
        match self.moment() {
            (Moment::Draw, _) => "A draw. Neither of us blinked. Again?",
            (Moment::Won(true), _) => self.pick(&[
                "You got me. Well played! I want a rematch.",
                "Beautifully done. I didn't see it coming.",
            ]),
            (Moment::Won(false), _) => self.pick(&[
                "That's the game. Good fight. Shall we go again?",
                "Mine this time. You made me work for it.",
            ]),
            (Moment::Paused, _) => "Take your time. I'm not going anywhere.",
            (Moment::Nag(n), _) => [
                "No rush. Well, a little rush.",
                "Still there?",
                "The clock is ticking, you know.",
                "I've counted every square. Twice.",
            ][n % 4],
            (Moment::Start, _) => match self.settings.variant {
                Variant::Chess960 => "Shuffled pieces! No memorised openings to save us now.",
                Variant::Horde => "That is a lot of pawns. Ready?",
                Variant::KingOfTheHill => "Race you to the middle of the board.",
                Variant::Atomic => "Mind the explosions. Ready?",
                Variant::Antichess => "Loser wins today. Please, take my pieces.",
                Variant::Crazyhouse => "Whatever you lose, I get to keep. Ready?",
                _ => "Hello, I'm Eloi. Good luck, and have fun!",
            },
            (Moment::Check, true) => self.pick(&[
                "Check? Bold. Let me find a way out.",
                "Hey, leave my king alone!",
                "I see it, I see it. Moving.",
                "My king would like a word with you.",
            ]),
            (Moment::Check, false) => self.pick(&[
                "Check!",
                "Check. Your king looks nervous.",
                "Knock knock. Check.",
                "Check. Mind your head.",
            ]),
            (Moment::Promotion, true) => "That pawn went a long way. I should have stopped it.",
            (Moment::Promotion, false) => "Look how much my little pawn has grown!",
            (Moment::Capture(queen), yours) => match (self.settings.variant, yours) {
                (Variant::Atomic, _) => {
                    self.pick(&["Boom!", "Kaboom!", "Well, that corner is gone."])
                }
                (Variant::Antichess, true) => "Thank you for taking that off my hands.",
                (Variant::Antichess, false) => "Ugh, you made me eat that.",
                (_, true) if queen => "My queen! You'll pay for that.",
                (_, false) if queen => "Your queen! I'll take good care of her.",
                (_, true) => self.pick(&[
                    "Ouch. I was using that.",
                    "Hmm, you can have that one.",
                    "You took it? Let me think about that.",
                    "I liked that one.",
                    "Fine. I have others.",
                ]),
                (_, false) => self.pick(&[
                    "I'll take that, thank you.",
                    "Mine now.",
                    "You weren't using that, were you?",
                    "One for my collection.",
                    "That one was looking at me funny.",
                ]),
            },
            (Moment::Castle, true) => "Tucking your king away? Sensible.",
            (Moment::Castle, false) => "My king feels much safer now.",
            (Moment::Quiet, true) => self.pick(&[
                "Interesting. Let me think...",
                "Hmm, what are you up to?",
                "I see. Give me a moment.",
                "That wasn't what I expected.",
                "Now that is a move.",
            ]),
            (Moment::Quiet, false) => {
                let score = self
                    .white_score()
                    .map_or(0, |cp| if self.human == Player::White { -cp } else { cp });
                match score {
                    300.. => self.pick(&[
                        "I like my position. Do you like yours?",
                        "Careful now, this is slipping away from you.",
                        "I have a good feeling about this one.",
                    ]),
                    ..=-300 => self.pick(&[
                        "You're making this very hard for me.",
                        "I may be in trouble here.",
                        "Don't get comfortable. I'm still fighting.",
                    ]),
                    _ => self.pick(&[
                        "Your move.",
                        "Let's see what you do with that.",
                        "It's close. I'm enjoying this.",
                        "I've got my eye on you.",
                        "Over to you.",
                    ]),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chess::Setup;
    use std::time::Duration;

    fn play(t: &mut ChessTable, uci: &str) {
        assert!(
            t.commit(t.game.position().parse_move(uci).unwrap()),
            "{uci}"
        );
    }
    fn speakers(t: &ChessTable) -> Vec<bool> {
        t.conversation().iter().map(|line| line.0).collect()
    }
    #[test]
    fn dialogue_follows_the_board_the_speaker_and_the_result() {
        let mut t = ChessTable::new(None);
        let greeting = t.dialogue();
        assert_eq!(speakers(&t), [false, true]);
        assert!(greeting.contains("I'm Eloi"));
        play(&mut t, "e2e4");
        assert_eq!(t.dialogue(), "Interesting. Let me think...");
        assert_eq!(speakers(&t), [true, false], "you speak, then Eloi answers");
        play(&mut t, "d7d5");
        assert_eq!(speakers(&t), [false]);
        // A White-relative score must be read from Eloi's (Black's) side.
        t.info.score_known = true;
        t.info.mover = Some(Player::White);
        t.info.score = 500;
        assert_eq!(t.dialogue(), "I may be in trouble here.");
        t.info.score = -500;
        assert!(t.dialogue().starts_with("Careful now"));
        play(&mut t, "e4d5");
        assert!(t.dialogue().contains("you can have that one"));
        assert_eq!(t.conversation()[0], (true, "I'll have that."));
        play(&mut t, "d8d5");
        assert!(t.dialogue().contains("You weren't using that"));
        play(&mut t, "b1c3");
        play(&mut t, "d5e5");
        assert!(t.dialogue().starts_with("Check."));
        assert_eq!(t.moment(), (Moment::Check, false));
        t.paused = true;
        assert!(t.dialogue().contains("Take your time"));
        assert_eq!(speakers(&t), [false]);
        t.control(6);
        assert_eq!(t.moment(), (Moment::Won(false), false));
        assert_eq!(speakers(&t), [false, true]);
        t.finished = Some("White wins on time".into());
        assert_eq!(t.moment(), (Moment::Won(true), true));
        assert_eq!(speakers(&t), [false, true], "Eloi concedes, then you reply");
        t.finished = Some("Draw".into());
        assert_eq!(t.moment().0, Moment::Draw);
        t.start_game(Setup::default());
        assert_eq!(t.dialogue(), greeting);
    }
    #[test]
    fn eloi_nags_a_slow_human_until_the_move_and_never_itself() {
        let mut t = ChessTable::new(None);
        t.charge(Duration::from_secs(PATIENCE - 1));
        assert_eq!(t.moment().0, Moment::Start);
        t.charge(Duration::from_secs(1));
        assert_eq!(t.moment().0, Moment::Nag(0));
        assert_eq!((speakers(&t), t.gag()), (vec![false], Gag::Snore));
        t.charge(Duration::from_secs(PATIENCE));
        assert_eq!(t.moment().0, Moment::Nag(1));
        play(&mut t, "e2e4");
        t.charge(Duration::from_secs(PATIENCE * 2));
        assert_eq!(t.moment().0, Moment::Quiet);
        play(&mut t, "e7e5");
        assert_eq!(t.moment().0, Moment::Quiet, "a new turn starts patient");
        t.charge(Duration::from_secs(PATIENCE));
        t.control(1);
        assert_eq!(t.moment().0, Moment::Start, "undo starts patient");
    }
    #[test]
    fn brainrot_mode_cycles_and_scores_aura_that_undo_takes_back() {
        let mut t = ChessTable::new(None);
        let greeting = t.dialogue();
        t.control(9);
        assert_eq!(t.voice, Voice::Brainrot);
        assert!(t.conversation()[0].1.contains("Skibidi"));
        assert_eq!((t.gag(), t.aura()), (Gag::Airhorn, [0, 0]));
        play(&mut t, "e2e4");
        assert_eq!(t.gag(), Gag::Cook);
        play(&mut t, "d7d5");
        assert_eq!(t.gag(), Gag::Banana);
        play(&mut t, "e4d5");
        assert_eq!((t.gag(), t.aura()), (Gag::Honk, [100, -50]));
        assert!(t.conversation()[1].1.contains("crazy work"));
        play(&mut t, "d8d5");
        play(&mut t, "b1c3");
        play(&mut t, "d5e5");
        assert_eq!((t.gag(), t.aura()), (Gag::Bonk, [50, 117]));
        t.control(1);
        assert_eq!(t.aura(), [50, 50]);
        t.control(9);
        assert_eq!(t.voice, Voice::Off);
        t.start_game(Setup::default());
        assert_eq!(t.voice, Voice::Off, "a new game must not unmute Eloi");
        assert_eq!(t.conversation()[0].1, greeting);
    }
}

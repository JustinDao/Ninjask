//! Forme changes: Disguise, Stance Change, Hunger Switch, Zen Mode and species changes.

use crate::battle::{Battle, MonRef};
use crate::dex::types::*;
use crate::dex::Move;
use crate::kinds::AbilityKind;

impl Battle {
    /// Showdown `setSpecies`: the species, its types and stats (HP aside),
    /// and the stored speed becomes the new Speed stat.
    pub(crate) fn set_species(&mut self, r: MonRef, species: SpeciesId) {
        self.reset_type_knowledge(r);
        let sp = self.dex.species(species).clone();
        let m = self.mon_mut(r);
        let nature = crate::dex::Nature {
            plus: m.nature_plus,
            minus: m.nature_minus,
        };
        let stats = crate::dex::team::champions_stats(&sp.base_stats, &m.points, nature);
        m.species = species;
        m.types = sp.types;
        m.added_type = NO_TYPE;
        for st in [Stat::Atk, Stat::Def, Stat::Spa, Stat::Spd, Stat::Spe] {
            m.stats[st as usize] = stats[st as usize];
        }
        m.speed = m.stats[Stat::Spe as usize] as i32;
    }

    /// `clearVolatile` -> `setSpecies(baseSpecies)` on switching out or
    /// fainting: a temporary forme (Aegislash-Blade) reverts, silently.
    pub(crate) fn revert_forme(&mut self, r: MonRef) {
        let m = self.mon(r);
        if m.species != m.base_species {
            self.set_species(r, m.base_species);
        }
    }

    /// Champions `formeChange`. A temporary change shows `-formechange`,
    /// naming the ability when the change runs in the ability's own event
    /// (`ability`, Showdown's `this.effect`); a permanent one becomes the
    /// base species and shows `detailschange`.
    pub(crate) fn forme_change(
        &mut self,
        r: MonRef,
        name: &str,
        permanent: bool,
        ability: Option<&str>,
    ) {
        let Some(sp) = self.dex.species_id(name) else {
            return;
        };
        self.set_species(r, sp);
        let ident = self.ident(r);
        if permanent {
            self.mon_mut(r).base_species = sp;
            let details = self.details(r.0, r.1);
            log_line!(self, "|detailschange|{ident}|{details}");
        } else {
            match ability {
                Some(a) => log_line!(self, "|-formechange|{ident}|{name}||[from] ability: {a}"),
                None => log_line!(self, "|-formechange|{ident}|{name}|"),
            }
        }
    }

    /// Stance Change: Aegislash takes its Blade forme for an attack and its
    /// Shield forme for King's Shield.
    pub(crate) fn stance_change(&mut self, r: MonRef, mv: &Move) {
        if self.dex.species(self.mon(r).species).base_species != "Aegislash"
            || self.mon(r).transformed.is_some()
        {
            return;
        }
        if mv.category == Category::Status && mv.id != "kingsshield" {
            return;
        }
        let target = if mv.id == "kingsshield" {
            "Aegislash"
        } else {
            "Aegislash-Blade"
        };
        if self.dex.species(self.mon(r).species).name != target {
            // A runEvent handler: Showdown's `this.effect` is not the ability.
            self.forme_change(r, target, false, None);
        }
    }

    /// Hunger Switch's `onResidual` (order 29): Morpeko and Morpeko-Hangry
    /// trade formes.
    pub(crate) fn hunger_switch(&mut self, r: MonRef) {
        // The handler was sorted while Gastro Acid could not hide it; the
        // run skips a suppressed ability.
        if !self.has_ability(r, AbilityKind::HungerSwitch) {
            return;
        }
        let sp = self.dex.species(self.mon(r).species);
        if sp.base_species != "Morpeko" {
            return;
        }
        let target = if sp.name == "Morpeko" {
            "Morpeko-Hangry"
        } else {
            "Morpeko"
        };
        self.forme_change(r, target, false, None);
    }

    /// Disguise's handlers act while the Pokémon is Mimikyu in disguise.
    pub(crate) fn disguised(&self, t: MonRef) -> bool {
        self.has_ability(t, AbilityKind::Disguise)
            && self.dex.species(self.mon(t).species).id == "mimikyu"
    }

    /// Ice Face's handlers act while the Pokémon is Eiscue with intact ice.
    pub(crate) fn ice_faced(&self, t: MonRef) -> bool {
        self.has_ability(t, AbilityKind::IceFace)
            && self.dex.species(self.mon(t).species).id == "eiscue"
    }

    /// Disguise's and Ice Face's `onEffectiveness` and `onCriticalHit`: a hit
    /// on the shield (not on a substitute) is neutral and can't be critical.
    pub(crate) fn disguise_shields(&self, src: MonRef, t: MonRef, mv: &Move) -> bool {
        !self.hits_substitute(src, t, mv)
            && ((mv.category != Category::Status && self.disguised(t))
                || (mv.category == Category::Physical && self.ice_faced(t)))
    }

    /// Disguise's and Ice Face's `onDamage` (priority 1) for damage from a
    /// move: the shield takes it, and the Damage event stops there.
    pub(crate) fn disguise_damage(&mut self, t: MonRef, from: &str, physical_move: bool) -> bool {
        if self.disguised(t) {
            let ti = self.ident(t);
            log_line!(self, "|-activate|{ti}|ability: Disguise");
            self.mon_mut(t).ability_state.busted = Some(true);
            self.add_health(format_args!("|-damage|{ti}"), t, from);
            return true;
        }
        if physical_move && self.ice_faced(t) {
            let ti = self.ident(t);
            log_line!(self, "|-activate|{ti}|ability: Ice Face");
            self.mon_mut(t).ability_state.busted = Some(true);
            self.add_health(format_args!("|-damage|{ti}"), t, from);
            return true;
        }
        false
    }

    /// Ice Face's `onStart` / `onWeatherChange`: restores Eiscue in Snow.
    pub(crate) fn ice_face_weather(&mut self, r: MonRef) {
        if !self.has_ability(r, AbilityKind::IceFace) {
            return;
        }
        let m = self.mon(r);
        if m.hp == 0 || !m.is_active {
            return;
        }
        if self.effective_weather() == Some(crate::state::Weather::Snow)
            && self.dex.species(m.species).id == "eiscuenoice"
        {
            let ident = self.ident(r);
            log_line!(self, "|-activate|{ident}|ability: Ice Face");
            self.mon_mut(r).ability_state.busted = Some(false);
            self.forme_change(r, "Eiscue", true, Some("Ice Face"));
        }
    }

    /// Shields Down's `onStart` and `onResidual`: Meteor above half HP, Core at or below.
    pub(crate) fn shields_down(&mut self, r: MonRef) {
        if !self.has_ability(r, AbilityKind::ShieldsDown) {
            return;
        }
        let m = self.mon(r);
        if m.hp == 0 || m.transformed.is_some() {
            return;
        }
        let base_sp = self.dex.species(m.base_species);
        if base_sp.base_species != "Minior" {
            return;
        }
        let is_meteor = self.dex.species(m.species).id == "miniormeteor";
        if m.hp as u32 * 2 > m.maxhp as u32 {
            if !is_meteor {
                self.forme_change(r, "Minior-Meteor", false, Some("Shields Down"));
            }
        } else if is_meteor {
            let set_name = self.dex.species(m.set_species).name.clone();
            self.forme_change(r, &set_name, false, Some("Shields Down"));
        }
    }

    /// Whether Shields Down Meteor forme currently blocks status / Yawn.
    pub(crate) fn shields_down_meteor(&self, t: MonRef) -> bool {
        self.has_ability(t, AbilityKind::ShieldsDown)
            && self.mon(t).transformed.is_none()
            && self.dex.species(self.mon(t).species).id == "miniormeteor"
    }

    /// Commander's `onStart`, `onAnySwitchIn` (priority -2) and `onUpdate`
    /// (`data/abilities.ts` `commander.onUpdate`): Tatsugiri enters ally
    /// Dondozo's mouth and gives +2 to Atk, SpA, Spe, Def, SpD.
    pub(crate) fn commander_update(&mut self, r: MonRef) {
        if !self.dex.format.doubles || !self.has_ability(r, AbilityKind::Commander) {
            return;
        }
        if matches!(
            self.queue.front().map(|a| a.kind),
            Some(crate::state::ActionKind::RunSwitch { .. })
        ) {
            return;
        }
        let ally = self.allies_of(r).into_iter().next();
        if self.mon(r).switch_flag || ally.is_some_and(|a| self.mon(a).switch_flag) {
            return;
        }
        let valid = ally.is_some_and(|a| {
            self.dex.species(self.mon(r).base_species).base_species == "Tatsugiri"
                && self.dex.species(self.mon(a).base_species).base_species == "Dondozo"
        });
        if !valid {
            if self.mon(r).vol.commanding {
                self.mon_mut(r).vol.commanding = false;
            }
            return;
        }
        let ally = ally.unwrap();
        if !self.mon(r).vol.commanding {
            if self.mon(ally).vol.commanded.is_some() {
                return;
            }
            // Cancel Tatsugiri's queued action.
            self.queue.retain(|a| match a.kind {
                crate::state::ActionKind::Move { side, mon, .. }
                | crate::state::ActionKind::MegaEvo { side, mon }
                | crate::state::ActionKind::Switch { side, mon, .. } => {
                    !(side == r.0 && mon == r.1)
                }
                _ => true,
            });
            let (ri, ai) = (self.ident(r), self.ident(ally));
            log_line!(self, "|-activate|{ri}|ability: Commander|[of] {ai}");
            self.mon_mut(r).vol.commanding = true;
            self.mon_mut(ally).vol.commanded = Some(r);
            // `commanded.onStart`: boost({ atk: 2, spa: 2, spe: 2, def: 2, spd: 2 }, pokemon)
            let mut mb = MoveBoosts {
                vals: [0; 7],
                order: [
                    Boost::Atk as u8,
                    Boost::Spa as u8,
                    Boost::Spe as u8,
                    Boost::Def as u8,
                    Boost::Spd as u8,
                    Boost::Accuracy as u8,
                    Boost::Evasion as u8,
                ],
            };
            mb.vals[Boost::Atk as usize] = 2;
            mb.vals[Boost::Spa as usize] = 2;
            mb.vals[Boost::Spe as usize] = 2;
            mb.vals[Boost::Def as usize] = 2;
            mb.vals[Boost::Spd as usize] = 2;
            self.boost_listed(
                ally,
                &mb,
                Some(ally),
                crate::kinds::EffectRef::Other,
                false,
                false,
            );
        } else if self.mon(ally).fainted {
            self.mon_mut(r).vol.commanding = false;
        }
    }
}

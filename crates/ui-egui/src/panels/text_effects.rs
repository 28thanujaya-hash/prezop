//! Format › Format Text Effects… of a chart: the shadow and glow of its title, labels and legend.

use craft::i18n::Word;
use craft::ui::buttons::Button;
use craft::ui::contract::{Props as _, Show as _, ShowContainer as _};
use craft::ui::display::{Shade, Text};
use craft::ui::runtime::env::UnitKind;
use craft::ui::sections::Section;
use deckcraft_model::ShapeKind;
use deckcraft_model::style::Effects;
use egui::Ui;
use serde_json::json;

use super::color_row::color_row;
use super::format_shape::amount_slider as slider;
use super::{cref_param, effect_presets, run};
use crate::SlideApp;

const SET: &str = "chart.textEffects";

pub(super) fn text_effects(app: &mut SlideApp, ui: &mut Ui) {
    let selected = app.session.active().and_then(|d| match d.selected_shapes().first() {
        Some(s) => match &s.kind {
            ShapeKind::Chart(c) => Some((s.id.0, c.text_effects.clone())),
            _ => None,
        },
        None => None,
    });
    let Some((id, fx)) = selected else {
        Text::new(Word::plain(tl!("Select a chart to give its text a shadow or a glow."))).shade(Shade::Muted).show(ui);
        return;
    };
    Section::fixed(Word::plain(tl!("Shadow"))).id_salt((id, "textShadow")).show(ui, |ui, _| {
        let current = effect_presets::shadow_preset_id(&Effects { outer_shadow: fx.shadow.clone(), ..Default::default() });
        if let Some(value) = effect_presets::text_shadow_row(ui, current) {
            run(app, SET, json!({"shadow": value}));
        }
        if let Some(shadow) = &fx.shadow {
            color_row(app, ui, &format!("chartText:{id}:shadow"), "Color", None, |app, color| {
                run(app, SET, json!({"shadowProps": {"color": color.as_ref().map(cref_param)}}));
            });
            for (label, value, range, unit, key, scale) in [
                ("Transparency", (1.0 - shadow.color.alpha()) * 100.0, 0.0..=100.0, UnitKind::Percent, "transparency", 0.01),
                ("Blur", shadow.blur, 0.0..=100.0, UnitKind::Points, "blur", 1.0),
                ("Angle", shadow.dir, 0.0..=359.0, UnitKind::Degrees, "dir", 1.0),
                ("Distance", shadow.dist, 0.0..=200.0, UnitKind::Points, "dist", 1.0),
            ] {
                if let Some(value) = slider(ui, label, value, range, unit) {
                    run(app, SET, json!({"shadowProps": {key: value * scale}}));
                }
            }
        }
    });
    Section::fixed(Word::plain(tl!("Glow"))).id_salt((id, "textGlow")).show(ui, |ui, _| {
        let radius = fx.glow.as_ref().map_or(0.0, |glow| glow.radius);
        if let Some(value) = effect_presets::glow_row(ui, radius) {
            run(app, SET, json!({"glowProps": {"radius": value}}));
        }
        if let Some(value) = slider(ui, "Size", radius, 0.0..=150.0, UnitKind::Points) {
            run(app, SET, json!({"glowProps": {"radius": value}}));
        }
        if let Some(glow) = &fx.glow {
            color_row(app, ui, &format!("chartText:{id}:glow"), "Color", None, |app, color| {
                run(app, SET, json!({"glowProps": {"color": color.as_ref().map(cref_param)}}));
            });
            if let Some(value) = slider(ui, "Transparency", (1.0 - glow.color.alpha()) * 100.0, 0.0..=100.0, UnitKind::Percent) {
                run(app, SET, json!({"glowProps": {"transparency": value * 0.01}}));
            }
        }
    });
    if Button::new(Word::plain(tl!("Reset Effects"))).show(ui).clicked() {
        run(app, SET, json!({"reset": true}));
    }
}

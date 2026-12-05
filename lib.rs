//! Jadinho: practice port of the smallest part of Jade (by Snownee, CC BY-NC-SA 4.0).
//! Shows the name of the block under the crosshair.
use mod_api::{
    self, BlockMetadata, CrosshairTarget, GuiLayerPlacement, Hooks, HostBlockStates,
    RegisterGuiLayersEvent, RegistrationContext, Text,
};

#[derive(Default)]
struct Mod;

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    fn register_gui_layers(&self, _: &RegistrationContext, event: &mut RegisterGuiLayersEvent<'_>) {
        event.layers.register(
            "jadinho:target".into(),
            GuiLayerPlacement::Above("minecraft:hotbar".into()),
            Box::new(|host, draw| {
                let Some(CrosshairTarget::Block { state, .. }) = host.crosshair_target() else {
                    return;
                };
                let states = host.block_states();
                let Ok(id) = states.name(state.block()) else {
                    return;
                };
                let label = Text::translate(translation_key(id), Vec::new());
                let [width, _] = draw.size();
                let x = width / 2.0 - 70.0;
                let result = draw.draw_gui(&mut |canvas| {
                    canvas.fill([x, 4.0, 140.0, 18.0], 0xC010_1010)?;
                    canvas.text(&label, [x + 6.0, 9.0], 0xFFFF_FFFF, true)?;
                    Ok(())
                });
                if let Err(why) = result {
                    eprintln!("jadinho not drawn: {why:?}");
                }
            }),
        );
    }
}

fn translation_key(id: &str) -> String {
    format!("block.{}", id.replace([':', '/'], "."))
}

//! Jadinho: treino de uma pequena funcionalidade do Jade, de Snownee.
//! Mostra o nome traduzido do bloco sob a mira.
use mod_api::{
    self, BlockMetadata, ClientHost, CrosshairTarget, GuiLayer, GuiLayerDrawEvent,
    GuiLayerPlacement, Hooks, HostBlockStates, RegisterGuiLayersEvent,
    RegistrationContext, Text,
};

#[derive(Default)]
struct Mod;

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    fn register_gui_layers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterGuiLayersEvent<'_>,
    ) {
        event.layers.push(GuiLayer {
            id: "jadinho:target".into(),
            placement: GuiLayerPlacement::Above("minecraft:hotbar".into()),
        });
    }

    fn gui_layer_draw(&self, host: &dyn ClientHost, event: &mut GuiLayerDrawEvent<'_>) {
        if event.layer != "jadinho:target" {
            return;
        }

        let Some(CrosshairTarget::Block { state, .. }) = host.crosshair_target() else {
            return;
        };
        let states = host.block_states();
        let Ok(id) = states.name(state.block()) else {
            return;
        };

        let label = Text::translate(translation_key(id), Vec::new());
        let [width, _] = event.draw.size();
        let x = width / 2.0 - 70.0;
        event.draw.fill([x, 4.0, 140.0, 18.0], 0xC010_1010);
        event.draw.text(&label, [x + 6.0, 9.0], 0xFFFF_FFFF, true);
    }
}

fn translation_key(id: &str) -> String {
    format!("block.{}", id.replace([':', '/'], "."))
}

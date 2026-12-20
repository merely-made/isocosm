use super::*;

pub(super) fn token_el(ui: &UiState, token: &Token) -> UiChild {
    let geo = &ui.geo;
    let elev = *ui
        .map
        .elevation
        .get(token.at.0.max(0) as u32, token.at.1.max(0) as u32)
        .unwrap_or(&0) as i32;
    let (cx, cy) = geo.tile_to_screen(token.at, elev);
    let z = depth_key(token.at, elev) + 2;
    let s = ui.board_scale;
    let (x, y) = (cx - TOKEN_BOX.0 / 2.0 * s, cy - 32.0 * s);
    let mut class = format!("token token-{}", token.sprite);
    let facing = match token.facing {
        isocosm_core::Facing::South => "south",
        isocosm_core::Facing::East => "east",
        isocosm_core::Facing::North => "north",
        isocosm_core::Facing::West => "west",
    };
    class.push_str(&format!(" token-facing-{facing}"));
    if let Some(inventory) = ui.inventories.get(&token.id) {
        for item_id in inventory.equipped.values() {
            if let Some(item) = inventory.items.get(item_id) {
                for layer in item.appearance_layers() {
                    class.push_str(" token-layer-");
                    class.push_str(&layer_class(layer));
                }
            }
        }
    }
    let flipped = token.sprite != "tower-beast"
        && !ui.appearance.has_class(&token.sprite)
        && matches!(
            token.facing,
            isocosm_core::Facing::East | isocosm_core::Facing::North
        );
    if flipped {
        class.push_str(" token-flip");
    }
    let id = token.id;

    let mut wrapper = "beat".to_owned();
    if let Some(beat) = ui.beats.get(&id) {
        wrapper.push_str(" beat-");
        wrapper.push_str(beat);
    }
    let down = ui.map.is_defeated(id);
    if down {
        wrapper.push_str(" beat-down");
    }
    if let Some(conditions) = ui.map.conditions.get(&id) {
        for (name, value) in conditions {
            wrapper.push_str(" cond-");
            wrapper.push_str(name);
            if *value > 1 {
                wrapper.push_str(&format!(" cond-{name}-{value}"));
            }
        }
    }
    if ui.picking_target() && !down {
        wrapper.push_str(" beat-targetable");
    }
    let look = crate::appearance::LookInput::of(ui, token);
    let own = if look.is_bare() {
        None
    } else {
        ui.appearance_bakes
            .uri(
                &ui.appearance,
                &look,
                crate::appearance::bake_facing_of(token.facing),
                &crate::theme::BOARD_BAKE,
            )
            .map(|uri| format!("background-image: url(\"{uri}\"); {}", crate::theme::SPRITE_FIT))
    };
    let sprite_el = el("div", ()).attr("class", class);
    let sprite: Vec<UiChild> = vec![if s == 1.0 {
        match own {
            Some(style) => Box::new(sprite_el.attr("style", style)),
            None => Box::new(sprite_el),
        }
    } else {
        let mut style = format!(
            "width: {}px; height: {}px;",
            TOKEN_BOX.0 * s,
            TOKEN_BOX.1 * s
        );
        if let Some(own) = &own {
            style.push(' ');
            style.push_str(own);
        }
        if flipped {
            style.push_str(&format!(
                " transform: translateX({}px) scaleX(-1);",
                TOKEN_BOX.0 * s
            ));
        }
        Box::new(sprite_el.attr("style", style))
    }];
    standing_on(
        clickable(
            el("div", sprite)
                .attr("class", wrapper)
                .attr("style", placed(ui, (x, y), TOKEN_BOX, z)),
            move |ui: &mut UiState, _| {
                if ui.picking_target() {
                    ui.pick_action_target(id);
                } else {
                    ui.click_token(id);
                }
            },
        ),
        token.at,
    )
}

fn layer_class(key: &str) -> String {
    key.chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect()
}

pub(super) fn marker_el(
    ui: &UiState,
    token_id: isocosm_core::TokenId,
    class: &str,
) -> Option<UiChild> {
    let token = ui.map.token(token_id)?;
    let elev = *ui
        .map
        .elevation
        .get(token.at.0.max(0) as u32, token.at.1.max(0) as u32)
        .unwrap_or(&0) as i32;
    let (cx, cy) = ui.geo.tile_to_screen(token.at, elev);
    let z = depth_key(token.at, elev) + 1;
    let s = ui.board_scale;
    let (x, y) = (cx - MARKER_BOX.0 / 2.0 * s, cy - MARKER_BOX.1 / 2.0 * s);
    Some(standing_on(
        el("div", ())
            .attr("class", class.to_owned())
            .attr("style", placed(ui, (x, y), MARKER_BOX, z)),
        token.at,
    ))
}

#[cfg(test)]
mod layer_class_tests {
    use super::layer_class;

    #[test]
    fn equipment_layer_keys_map_to_stable_css_classes() {
        assert_eq!(layer_class("effect:Flame"), "effect-flame");
        assert_eq!(layer_class("weapon/longsword +1"), "weapon-longsword--1");
    }
}

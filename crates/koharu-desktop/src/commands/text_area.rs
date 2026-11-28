//! Text that detection missed, marked by hand.
// Fork addition: upstream's marked area only feeds Generative Fill.

use std::sync::Arc;

use anyhow::Context as _;
use koharu_scene::{Content, Created, Edit, Layer, LayerId, LayerKind, Op};
use kurbo::{BezPath, Point, Shape as _};
use serde_json::json;
use tauri::State;

use super::Result;
use crate::app::App;

/// Makes the area the marquee and the lasso marked a new text block, as if
/// detection had found text there: its source is the area's box, its mask
/// the area, drawn above the page's other layers. `label` is the undo step's
/// name, in the interface's language. Answers the block, which the interface
/// then runs the pipeline's later stages on, or `None` while no area is
/// marked. The area is dropped, as Photoshop drops a selection a command
/// used.
#[tauri::command]
#[specta::specta]
pub async fn add_text_from_area(
    app: State<'_, Arc<App>>,
    label: String,
) -> Result<Option<LayerId>> {
    let Some((page, rect, pixels)) = app.screen.area().await.ok().flatten() else {
        return Ok(None);
    };
    let editing = Arc::clone(&app);
    let block = tokio::task::spawn_blocking(move || -> anyhow::Result<LayerId> {
        // As upstream's text block tool (`koharu-canvas` `tools/block.rs`)
        // places its block: in the balloon under the area's middle, else in
        // the panel, else on the page, above what's already there.
        let (parent, above) = {
            let session = editing.session()?;
            let session = session.lock();
            let project = session.project();
            let layers = &project.page(page)?.layers;
            let middle = Point::new(
                f64::from(rect.x) + f64::from(rect.width) / 2.0,
                f64::from(rect.y) + f64::from(rect.height) / 2.0,
            );
            match [LayerKind::Balloon, LayerKind::Panel]
                .into_iter()
                .find_map(|kind| under(layers, kind, middle))
            {
                Some(holder) => (Some(holder.id), holder.children.len()),
                None => (None, layers.len()),
            }
        };
        let source = json!({
            "frame": {"box": {"bounds": {
                "x": rect.x,
                "y": rect.y,
                "width": rect.width,
                "height": rect.height,
            }}},
            // Taller than wide reads as Japanese's vertical lines, as
            // detection guesses without typography.
            "direction": if rect.height > rect.width { "vertical" } else { "horizontal" },
        });
        let ops: Vec<Op> = vec![
            serde_json::from_value(json!({
                "op": "add_layer",
                "id": "$area",
                "page": page,
                "parent": parent,
                "index": above,
                "layer": {"kind": "block", "role": "text", "source": source},
            }))?,
            Op::WritePixels {
                layer: "$area.mask"
                    .to_owned()
                    .try_into()
                    .map_err(anyhow::Error::msg)?,
                rect,
                pixels,
            },
        ];
        let change = editing.edit(Edit { label, ops })?;
        change
            .created
            .into_iter()
            .find_map(|created| match created {
                Created::Layer { id, .. } => Some(id),
                Created::Page { .. } => None,
            })
            .context("the edit made no block")
    })
    .await??;
    app.screen.deselect();
    Ok(Some(block))
}

/// The topmost unlocked layer of `kind` whose outline holds `at`, as the
/// text block tool's `under` finds it.
fn under(layers: &[Layer], kind: LayerKind, at: Point) -> Option<&Layer> {
    layers
        .iter()
        .rev()
        .filter(|layer| !layer.locked)
        .find_map(|layer| {
            under(&layer.children, kind, at).or_else(|| {
                let outline = match &layer.content {
                    Content::Panel(panel) => Some(&panel.outline),
                    Content::Balloon(balloon) => Some(&balloon.outline),
                    _ => None,
                };
                (layer.kind() == kind
                    && outline
                        .and_then(|outline| BezPath::from_svg(outline.as_str()).ok())
                        .is_some_and(|outline| outline.contains(at)))
                .then_some(layer)
            })
        })
}

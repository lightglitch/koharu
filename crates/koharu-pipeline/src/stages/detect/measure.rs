//! Detection on blocks: each block measured where it stands, as page
//! detection measures the letterings it finds, for a block it didn't find,
//! such as one added over text it missed.
// Fork addition: upstream refuses detection on blocks.

use koharu_ml::koharu_layout_highres::{Kind, Lettering, Mask, Typography};
use koharu_scene::{LayerId, Op, Ref, Role};
use rayon::prelude::*;
use serde_json::json;

use super::{Detection, kernels, layers};
use crate::{
    PipelineConfig, Stage,
    stages::{Task, action, key},
};

/// Gives each of the run's blocks on the page what detection gives a block
/// it adds: its source's frame, turn, direction, size, fill, and outline,
/// measured from its mask over the page, and the font model's reading of its
/// kernels, which placement picks its style by. The mask is the lettering's
/// glyphs to the typography, which closes it into the block they stand in, so
/// a mask drawn round the text, rather than over its glyphs, serves as well.
/// Its text, translation, mask, and clean-up stay.
pub(super) async fn measure(task: &Task, config: &PipelineConfig) -> anyhow::Result<()> {
    let member = &task.members[0];
    let read = member.clone();
    let found = tokio::task::spawn_blocking(move || -> anyhow::Result<_> {
        let _span =
            tracing::info_span!("measure", stage = %Stage::Detect, page = read.index + 1).entered();
        let Some((project, scan)) = read.scan()? else {
            return Ok(None);
        };
        let pixels = scan.to_rgb8();
        let (mut ids, mut letterings) = (Vec::new(), Vec::new());
        {
            let session = read.session.lock();
            for (id, block) in read.blocks(&project) {
                let tiles = session.tiles(block.mask.id, None)?;
                let Some((rect, mask)) = tiles.coverage(pixels.width(), pixels.height()) else {
                    continue;
                };
                // The coverage lies on the page.
                let (x, y) = (rect.x as u32, rect.y as u32);
                ids.push(id);
                letterings.push(Lettering {
                    kind: match block.role {
                        Role::Text => Kind::Text,
                        Role::Sfx => Kind::Onomatopoeia,
                    },
                    score: 1.0,
                    bbox: [x, y, x + rect.width, y + rect.height].map(|edge| edge as f32),
                    mask: Mask {
                        x,
                        y,
                        width: rect.width,
                        height: rect.height,
                        pixels: mask.into_raw(),
                    },
                    bubble: None,
                    panel: None,
                    room: None,
                });
            }
        }
        let typography: Vec<Option<Typography>> = letterings
            .par_iter()
            .map(|lettering| lettering.typography(&pixels))
            .collect();
        let crops = layers::crops(&letterings, &pixels);
        Ok(Some((ids, letterings, typography, crops)))
    })
    .await??;
    let Some((ids, letterings, typography, crops)) = found else {
        return Ok(());
    };
    if ids.is_empty() {
        return Ok(());
    }
    let key = key(Stage::Detect, config).expect("a detector is Koharu's");
    let model = config.detector.model;
    let kernels = kernels(task, member, key, model, crops, letterings.len()).await?;
    let name = model.to_string();
    member
        .apply(Stage::Detect, move |session| {
            let project = session.project();
            let mut ops = Vec::new();
            for (at, id) in ids.iter().enumerate() {
                // A block removed meanwhile is measured no more.
                if project.layer(*id).is_err() {
                    continue;
                }
                ops.extend(measured(
                    *id,
                    &letterings[at],
                    typography[at].as_ref(),
                    kernels[at].as_ref(),
                    &name,
                )?);
            }
            Ok(ops)
        })
        .await
}

/// The ops giving block `id` what detection gives the block it adds for
/// `lettering`: its source as `layers::block` makes it, merged over the
/// block's, which keeps its text, and the record of its detection.
fn measured(
    id: LayerId,
    lettering: &Lettering,
    typography: Option<&Typography>,
    kernels: Option<&layers::Kernels>,
    model: &str,
) -> anyhow::Result<Vec<Op>> {
    let source = layers::block(lettering, typography)["source"].take();
    let detection = Detection {
        score: lettering.score,
        kernels: kernels.map(layers::rounded).unwrap_or_default(),
        stroke: typography.and_then(layers::stroke),
    };
    let parameters =
        (!detection.kernels.is_empty()).then(|| json!({"fonts": "YuzuMarker.FontDetection"}));
    let layer = Ref::from(id);
    Ok(vec![
        Op::UpdateLayer {
            layer: layer.clone(),
            patch: json!({ "source": source }),
        },
        Op::SetAttribute {
            layer: layer.clone(),
            namespace: "koharu".to_owned(),
            key: "detection".to_owned(),
            value: Some(serde_json::to_value(&detection)?),
        },
        Op::SetAttribute {
            layer,
            namespace: "c2pa".to_owned(),
            key: "detection".to_owned(),
            value: Some(action("c2pa.edited", model, parameters)),
        },
    ])
}

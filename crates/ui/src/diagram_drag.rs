//! Gestes communs aux schémas SVG (Atelier et contexte système).
//!
//! Le rendu reste propre à chaque surface ; seuls la capture du pointeur et le
//! passage écran → coordonnées du `viewBox` sont partagés ici.

use leptos::prelude::*;

/// Capte le pointeur sur le SVG : un glissement continue même si le curseur
/// sort du cadre, et le relâchement est toujours reçu par la même cible.
pub fn capture_pointer(svg_ref: NodeRef<leptos::svg::Svg>, pointer_id: i32) {
    if let Some(svg) = svg_ref.get() {
        let _ = svg.set_pointer_capture(pointer_id);
    }
}

pub fn release_pointer(svg_ref: NodeRef<leptos::svg::Svg>, pointer_id: i32) {
    if let Some(svg) = svg_ref.get() {
        let _ = svg.release_pointer_capture(pointer_id);
    }
}

/// Échelle écran → `viewBox` pour un SVG rendu avec `xMidYMid meet`.
pub fn scale_from_view(svg_ref: NodeRef<leptos::svg::Svg>, view_w: f64, view_h: f64) -> f64 {
    let Some(svg) = svg_ref.get() else {
        return 1.0;
    };
    let rect = svg.get_bounding_client_rect();
    if view_w <= 0.0 || view_h <= 0.0 || rect.width() <= 0.0 || rect.height() <= 0.0 {
        return 1.0;
    }
    (rect.width() / view_w)
        .min(rect.height() / view_h)
        .max(0.0001)
}

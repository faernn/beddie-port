//! The pieces the panels share, each drawn into a rectangle it is given.

use crate::canvas::Canvas;
use crate::geometry::{Point, Rect};
use crate::text::{self, Face, TextStyle};
use crate::theme::{Rgb, Theme};
use crate::{KeyHint, Vram};

const CONTROL_RADIUS: f32 = 7.0;
const BORDER: f32 = 1.0;
const WHITE: Rgb = Rgb::hex(0xffffff);

fn centered(canvas: &mut Canvas, rect: Rect, label: &str, style: TextStyle, colour: Rgb) {
    // Allow for rounding when the view adds padding and we subtract it.
    let label = text::fit(label, style, rect.width + 0.001);
    let x = rect.center().x - text::measure(&label, style) / 2.0;
    let y = text::baseline(rect.center().y, style);
    canvas.text(Point::new(x, y), &label, style, colour);
}

/// The Beddie crocodile mark, sampled from the launcher's logo: 48 x 27
/// cells of (r, g, b); black (0, 0, 0) is a hole (the art's own details
/// and the keyed background).
const CROC: [[(u8, u8, u8); 48]; 27] = [
    [(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(216,217,216),(253,253,253),(255,255,255),(0, 0, 0),(0, 0, 0),(0, 0, 0),],
    [(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(102,101,100),(0, 0, 0),(0, 0, 0),(255,255,255),(0, 0, 0),(0, 0, 0),],
    [(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(255,255,255),(0, 0, 0),(247,45,159),(247,45,159),(0, 0, 0),(255,255,255),(0, 0, 0),],
    [(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(255,255,255),(255,255,255),(253,253,253),(140,140,140),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(255,255,255),(26,26,25),(251,48,163),(247,45,159),(251,51,159),(249,49,147),(0, 0, 0),(175,175,175),],
    [(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(96,89,94),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(253,253,253),(0, 0, 0),(0, 0, 0),(0, 0, 0),(252,252,252),(253,253,253),(0, 0, 0),(0, 0, 0),(252,54,154),(252,57,149),(252,57,149),(252,57,149),(251,53,142),(253,253,253),],
    [(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(253,253,253),(0, 0, 0),(243,45,186),(246,46,180),(166,26,128),(0, 0, 0),(90,89,88),(252,252,252),(252,252,252),(0, 0, 0),(0, 0, 0),(247,45,159),(252,60,153),(252,57,149),(252,60,147),(252,58,144),(252,63,143),(251,57,138),(253,253,253),],
    [(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(118,118,119),(252,252,252),(0, 0, 0),(246,42,190),(246,42,190),(131,20,95),(249,46,173),(249,46,173),(70,10,43),(0, 0, 0),(0, 0, 0),(247,45,159),(252,54,154),(252,60,153),(252,60,147),(252,63,143),(252,63,143),(252,63,140),(251,62,133),(252,63,140),(253,253,253),],
    [(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(140,140,140),(253,253,253),(252,252,252),(0, 0, 0),(0, 0, 0),(246,42,190),(246,42,190),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(251,50,168),(251,48,163),(251,51,159),(252,60,153),(252,60,153),(252,58,144),(252,63,143),(252,63,143),(251,57,138),(253,68,140),(0, 0, 0),(221,50,126),(252,252,252),],
    [(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(96,89,94),(62,55,60),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(83,82,83),(0, 0, 0),(0, 0, 0),(252,45,198),(243,45,186),(249,47,185),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(251,48,163),(251,51,159),(252,56,159),(252,54,154),(252,60,147),(252,58,144),(252,63,143),(252,63,140),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(252,252,252),],
    [(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(253,253,253),(253,253,253),(251,251,251),(239,238,236),(69,68,67),(69,68,67),(246,246,246),(252,252,252),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(255,255,255),(0, 0, 0),(252,45,198),(249,47,185),(250,49,178),(250,49,178),(251,50,173),(251,50,168),(251,48,163),(251,51,159),(252,54,154),(252,57,149),(252,57,149),(252,60,147),(252,63,143),(252,63,140),(126,24,69),(253,68,140),(0, 0, 0),(0, 0, 0),(0, 0, 0),(251,251,251),(0, 0, 0),(0, 0, 0),],
    [(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(255,255,255),(253,253,253),(0, 0, 0),(0, 0, 0),(0, 0, 0),(28,4,44),(0, 0, 0),(143,142,141),(253,253,253),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(253,253,253),(253,253,253),(252,252,252),(197,196,194),(0, 0, 0),(0, 0, 0),(112,16,80),(250,49,178),(251,50,173),(252,53,164),(251,50,168),(252,56,159),(252,60,153),(252,60,153),(252,57,149),(252,60,147),(252,63,143),(253,68,140),(251,57,138),(252,63,140),(0, 0, 0),(253,68,140),(0, 0, 0),(0, 0, 0),(255,255,255),(252,252,252),(252,252,252),(0, 0, 0),],
    [(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(90,90,90),(253,253,253),(0, 0, 0),(0, 0, 0),(168,40,251),(168,40,251),(0, 0, 0),(0, 0, 0),(252,252,252),(36,17,29),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(255,255,255),(0, 0, 0),(0, 0, 0),(112,16,80),(252,45,198),(246,46,180),(249,46,173),(251,50,168),(252,53,164),(252,56,159),(252,56,159),(252,60,153),(252,60,147),(252,60,147),(253,64,148),(252,63,140),(251,57,138),(252,63,140),(0, 0, 0),(251,62,133),(79,78,77),(0, 0, 0),(253,253,253),(251,251,251),(252,252,252),(0, 0, 0),(0, 0, 0),(0, 0, 0),],
    [(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(255,255,255),(123,122,120),(0, 0, 0),(161,40,252),(168,40,251),(175,40,251),(0, 0, 0),(197,196,194),(251,251,251),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(211,211,211),(253,253,253),(255,255,255),(253,253,253),(255,255,255),(234,43,167),(250,49,178),(250,49,178),(251,50,173),(252,53,164),(252,53,164),(252,60,153),(252,60,153),(253,64,148),(253,64,148),(252,58,144),(252,63,140),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(253,253,253),(0, 0, 0),(177,177,177),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),],
    [(0, 0, 0),(0, 0, 0),(0, 0, 0),(255,255,255),(0, 0, 0),(67,11,103),(153,38,252),(168,40,251),(175,40,251),(0, 0, 0),(252,252,252),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(79,78,77),(0, 0, 0),(0, 0, 0),(0, 0, 0),(57,9,32),(249,47,185),(251,50,173),(252,53,164),(252,53,164),(252,56,159),(252,54,154),(252,60,153),(253,64,148),(253,64,148),(252,58,144),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(252,252,252),(0, 0, 0),(0, 0, 0),(252,252,252),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),],
    [(0, 0, 0),(0, 0, 0),(0, 0, 0),(26,26,25),(130,24,191),(153,38,252),(168,40,251),(175,40,251),(0, 0, 0),(252,252,252),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(183,181,179),(252,252,252),(253,253,253),(252,252,252),(0, 0, 0),(246,46,180),(249,47,185),(249,46,173),(249,46,173),(251,50,168),(252,53,164),(252,60,153),(252,60,153),(253,64,148),(253,64,148),(252,63,143),(253,64,148),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(251,251,251),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),],
    [(0, 0, 0),(0, 0, 0),(253,253,253),(0, 0, 0),(153,38,252),(168,40,251),(175,40,251),(0, 0, 0),(253,253,253),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(252,252,252),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(246,46,180),(251,50,173),(251,50,168),(252,53,164),(252,56,159),(252,56,159),(253,64,148),(252,60,153),(253,64,148),(252,63,143),(253,68,140),(252,72,127),(252,82,122),(253,94,114),(45,8,24),(0, 0, 0),(0, 0, 0),(0, 0, 0),(26,26,25),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),],
    [(0, 0, 0),(245,245,245),(0, 0, 0),(161,40,252),(168,40,251),(175,40,251),(191,42,248),(51,50,50),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(203,202,200),(252,252,252),(255,255,255),(0, 0, 0),(246,46,180),(250,49,178),(250,49,178),(249,46,173),(251,50,168),(251,48,163),(252,56,159),(252,60,153),(252,60,153),(253,64,148),(252,63,143),(253,68,140),(253,73,134),(253,79,127),(252,82,122),(253,94,114),(253,102,110),(253,116,100),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(255,255,255),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),],
    [(0, 0, 0),(252,252,252),(161,40,252),(168,40,251),(168,40,251),(184,41,250),(0, 0, 0),(253,253,253),(0, 0, 0),(0, 0, 0),(255,255,255),(190,190,189),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(249,46,173),(0, 0, 0),(0, 0, 0),(251,51,159),(0, 0, 0),(0, 0, 0),(0, 0, 0),(252,57,149),(253,64,148),(253,68,140),(253,68,140),(253,73,134),(253,79,127),(253,89,119),(253,102,110),(253,109,105),(253,116,100),(253,125,94),(253,136,83),(0, 0, 0),(0, 0, 0),(0, 0, 0),(252,252,252),(0, 0, 0),(0, 0, 0),(253,253,253),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),],
    [(0, 0, 0),(0, 0, 0),(168,40,251),(175,40,251),(184,41,250),(191,42,248),(0, 0, 0),(197,196,194),(0, 0, 0),(0, 0, 0),(0, 0, 0),(253,253,253),(236,39,185),(243,45,186),(246,46,180),(249,46,173),(247,45,159),(247,45,159),(0, 0, 0),(0, 0, 0),(0, 0, 0),(249,49,147),(252,57,149),(252,58,144),(252,63,143),(253,73,134),(252,72,127),(253,79,127),(253,89,119),(253,102,110),(253,109,105),(253,125,94),(253,131,89),(253,136,83),(253,142,80),(253,147,75),(252,157,56),(228,146,55),(0, 0, 0),(0, 0, 0),(113,112,111),(0, 0, 0),(0, 0, 0),(252,252,252),(0, 0, 0),(253,253,253),(252,252,252),(0, 0, 0),],
    [(253,253,253),(0, 0, 0),(184,41,250),(184,41,250),(191,42,248),(197,42,245),(0, 0, 0),(255,255,255),(253,253,253),(255,255,255),(253,253,253),(0, 0, 0),(0, 0, 0),(246,46,180),(251,50,173),(252,53,164),(251,51,159),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(252,58,144),(252,63,143),(253,68,140),(253,73,134),(252,82,122),(252,85,116),(253,102,110),(253,109,105),(253,125,94),(253,131,89),(253,142,80),(253,147,75),(253,147,75),(253,160,61),(253,165,52),(253,165,52),(253,176,36),(144,118,6),(245,244,243),(0, 0, 0),(253,253,253),(0, 0, 0),(253,253,253),(0, 0, 0),(253,253,253),(0, 0, 0),],
    [(253,253,253),(184,41,250),(191,42,248),(191,42,248),(197,42,245),(208,44,234),(214,45,227),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(252,45,198),(246,46,180),(249,46,173),(251,48,163),(0, 0, 0),(252,56,159),(0, 0, 0),(252,57,149),(0, 0, 0),(0, 0, 0),(45,8,24),(0, 0, 0),(251,62,133),(253,79,127),(253,89,119),(71,23,28),(253,102,110),(253,116,100),(253,125,94),(253,131,89),(253,142,80),(253,147,75),(253,155,66),(253,160,61),(253,165,52),(254,171,44),(253,176,36),(253,188,21),(253,195,13),(90,67,9),(253,203,9),(245,244,243),(0, 0, 0),(252,252,252),(0, 0, 0),(0, 0, 0),(0, 0, 0),],
    [(253,253,253),(197,42,245),(197,42,245),(208,44,234),(208,44,234),(220,46,219),(226,47,211),(226,47,211),(236,46,198),(241,47,193),(243,45,186),(246,46,180),(251,50,168),(251,48,163),(249,49,147),(251,51,159),(0, 0, 0),(251,53,142),(252,57,149),(251,57,138),(0, 0, 0),(251,62,133),(188,41,107),(252,72,127),(252,82,122),(253,94,114),(0, 0, 0),(253,116,100),(251,127,84),(253,131,89),(253,142,80),(253,147,75),(253,155,66),(252,157,56),(253,165,52),(253,176,36),(253,182,28),(253,188,21),(253,188,21),(253,195,13),(253,203,9),(253,209,7),(0, 0, 0),(253,209,7),(0, 0, 0),(253,209,7),(0, 0, 0),(0, 0, 0),],
    [(255,255,255),(202,43,240),(208,44,234),(214,45,227),(220,46,219),(226,47,211),(231,47,204),(236,46,198),(241,47,193),(243,45,186),(250,49,178),(251,50,173),(252,53,164),(0, 0, 0),(0, 0, 0),(0, 0, 0),(253,64,148),(251,53,142),(0, 0, 0),(251,57,138),(188,41,107),(251,62,133),(252,72,127),(252,85,116),(253,94,114),(253,109,105),(0, 0, 0),(253,125,94),(115,57,38),(253,136,83),(253,147,75),(253,155,66),(252,157,56),(186,108,49),(90,67,9),(224,161,26),(251,172,31),(253,195,13),(253,203,9),(253,203,9),(253,209,7),(253,209,7),(253,213,7),(253,213,7),(253,209,7),(253,209,7),(0, 0, 0),(0, 0, 0),],
    [(255,255,255),(214,45,227),(220,46,219),(220,46,219),(226,47,211),(231,47,204),(236,46,198),(243,45,186),(243,45,186),(246,46,180),(251,50,168),(251,51,159),(252,54,154),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(252,58,144),(0, 0, 0),(253,73,134),(252,72,127),(252,82,122),(252,85,116),(0, 0, 0),(0, 0, 0),(253,116,100),(0, 0, 0),(251,127,84),(0, 0, 0),(252,140,73),(253,155,66),(253,160,61),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(254,215,8),(254,215,8),(254,215,8),(253,213,7),(254,215,8),(253,213,7),(254,215,8),(252,252,252),(0, 0, 0),],
    [(255,255,255),(220,46,219),(226,47,211),(231,47,204),(236,46,198),(241,47,193),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(168,35,95),(252,54,154),(252,57,149),(126,24,69),(0, 0, 0),(0, 0, 0),(249,50,138),(188,41,107),(251,62,133),(252,72,127),(253,89,119),(252,85,116),(253,94,114),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(252,157,56),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(209,181,6),(253,219,7),(253,219,7),(253,213,7),(0, 0, 0),(251,251,251),(0, 0, 0),],
    [(253,253,253),(150,24,109),(236,46,198),(236,46,198),(241,47,193),(246,46,180),(0, 0, 0),(253,244,236),(253,243,234),(253,243,234),(249,49,147),(251,53,142),(251,53,142),(251,57,138),(57,9,32),(251,62,133),(251,57,138),(0, 0, 0),(252,72,127),(252,82,122),(250,95,108),(0, 0, 0),(0, 0, 0),(0, 0, 0),(253,245,237),(253,243,234),(253,243,234),(0, 0, 0),(0, 0, 0),(253,160,61),(0, 0, 0),(253,243,234),(253,243,234),(253,244,236),(227,227,225),(253,244,236),(253,243,234),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(253,253,253),(0, 0, 0),(0, 0, 0),],
    [(0, 0, 0),(0, 0, 0),(243,45,186),(250,49,178),(251,50,173),(252,53,164),(253,244,236),(253,243,234),(253,244,236),(0, 0, 0),(249,50,138),(251,53,142),(251,53,142),(251,57,138),(249,50,138),(251,57,138),(0, 0, 0),(0, 0, 0),(252,85,116),(250,95,108),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(253,243,234),(253,243,234),(253,245,237),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(253,243,234),(253,244,235),(253,244,235),(254,247,240),(253,245,237),(254,246,238),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(0, 0, 0),(253,253,253),(0, 0, 0),(0, 0, 0),(0, 0, 0),],
];

/// The mark the headers draw: the Beddie crocodile, sampled from the
/// launcher's logo. `size` is the drawn height; the width follows the
/// mark's own aspect (1055:591) and is returned, so callers place the
/// text after it.
pub fn logo(canvas: &mut Canvas, theme: &Theme, at: Point, size: f32) -> f32 {
    if !size.is_finite() || size <= 0.0 {
        return 0.0;
    }
    let _ = theme;
    let cell = size / 27.0;
    let cell_w = cell * 1055.0 / 591.0;
    for (ry, row) in CROC.iter().enumerate() {
        for (rx, colour) in row.iter().enumerate() {
            let (r, g, b) = *colour;
            if r == 0 && g == 0 && b == 0 {
                continue;
            }
            let x = at.x + rx as f32 * cell_w;
            let y = at.y + ry as f32 * cell;
            canvas.fill(Rect::new(x, y, x + cell_w + 0.5, y + cell + 0.5), Rgb([r, g, b]));
        }
    }
    48.0 * cell_w
}

/// The mark the headers draw: the Beddie crocodile, sampled from the
/// launcher's logo. `size` is the drawn height; the width follows the
/// mark's own aspect (1055:591) and is returned, so callers place the
/// text after it.

const CAP_STYLE: TextStyle = TextStyle::new(Face::SemiBold, 12.0);
const CAP_HEIGHT: f32 = 20.0;
const CAP_MIN: f32 = 22.0;
const CAP_PADDING: f32 = 6.0;
const CAP_RADIUS: f32 = 4.0;
const ARROW_LENGTH: f32 = 10.0;
const ARROW_HEAD: f32 = 2.2;
const ARROW_STROKE: f32 = 1.1;
const CAP_LABEL_MAX: f32 = 120.0;
const HINT_STYLE: TextStyle = TextStyle::new(Face::Regular, 14.0);
const HINT_GAP: f32 = 3.0;
const ACTION_MAX: f32 = 240.0;

fn arrow(key: &str) -> Option<Point> {
    match key {
        "Up" => Some(Point::new(0.0, -1.0)),
        "Down" => Some(Point::new(0.0, 1.0)),
        "Left" => Some(Point::new(-1.0, 0.0)),
        "Right" => Some(Point::new(1.0, 0.0)),
        _ => None,
    }
}

fn cap_width(key: &str) -> f32 {
    if let Some(d) = arrow(key) {
        if d.x == 0.0 { CAP_MIN } else { CAP_STYLE.size + CAP_PADDING * 2.0 }
    } else {
        (text::measure(key, CAP_STYLE).min(CAP_LABEL_MAX) + CAP_PADDING * 2.0).max(CAP_MIN)
    }
}

/// A key cap, its left and middle at `at`; its width.
pub fn key_cap(canvas: &mut Canvas, theme: &Theme, at: Point, key: &str) -> f32 {
    let rect = Rect::new(at.x, at.y - CAP_HEIGHT / 2.0, cap_width(key), CAP_HEIGHT);
    canvas.outline(rect, CAP_RADIUS, BORDER, theme.line_strong);
    if let Some(d) = arrow(key) {
        let c = rect.center();
        let p = |along: f32, across: f32| {
            Point::new(c.x + d.x * along - d.y * across, c.y + d.y * along + d.x * across)
        };
        let half = ARROW_LENGTH / 2.0;
        let tip = p(half, 0.0);
        let wing = |side| p(half - ARROW_HEAD, side);
        canvas.line(&[p(-half, 0.0), tip], ARROW_STROKE, theme.fg);
        canvas.line(&[wing(-ARROW_HEAD), tip, wing(ARROW_HEAD)], ARROW_STROKE, theme.fg);
    } else {
        centered(canvas, rect.inset(CAP_PADDING), key, CAP_STYLE, theme.fg);
    }
    rect.width
}

/// The caps of `hint` and what they do, from `at` (left, middle); the width.
pub fn key_hint(canvas: &mut Canvas, theme: &Theme, at: Point, hint: &KeyHint) -> f32 {
    let mut width = 0.0;
    for key in &hint.keys {
        width += key_cap(canvas, theme, Point::new(at.x + width, at.y), key) + HINT_GAP;
    }
    let action = text::fit(&hint.action, HINT_STYLE, ACTION_MAX);
    let baseline = Point::new(at.x + width, text::baseline(at.y, HINT_STYLE));
    width + canvas.text(baseline, &action, HINT_STYLE, theme.muted)
}

/// The width [`key_hint`] takes.
pub fn key_hint_width(hint: &KeyHint) -> f32 {
    let caps: f32 = hint.keys.iter().map(|key| cap_width(key) + HINT_GAP).sum();
    caps + text::measure(&text::fit(&hint.action, HINT_STYLE, ACTION_MAX), HINT_STYLE)
}

const SLAB_RADIUS: f32 = 5.0;
const SLAB_HIGHLIGHT: f32 = 0.24;

/// A leaning accent slab, the mark of what is chosen.
pub fn accent_slab(canvas: &mut Canvas, theme: &Theme, rect: Rect) {
    canvas.slab(rect, SLAB_RADIUS, theme.accent.mix(WHITE, SLAB_HIGHLIGHT), theme.accent);
}

const STEP_ARROW: f32 = 34.0;
const STEP_STYLE: TextStyle = TextStyle::new(Face::SemiBold, 15.0);
const CHEVRON_SCALE: f32 = 14.0 / 16.0;
const PIP_WIDTH: f32 = 12.0;
const PIP_HEIGHT: f32 = 3.0;
const PIP_GAP: f32 = 3.0;
const PIP_BOTTOM: f32 = 5.0;
const PIP_LIMIT: usize = 7;

/// The parts of a stepper, shared by drawing and hit testing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepperParts {
    pub previous: Rect,
    pub value: Rect,
    pub next: Rect,
}

pub fn stepper_parts(rect: Rect) -> StepperParts {
    let width = rect.width.max(0.0);
    let side = STEP_ARROW.min(width / 2.0);
    let value = Rect::new(rect.x + side, rect.y, width - side * 2.0, rect.height);
    StepperParts {
        previous: Rect::new(rect.x, rect.y, side, rect.height),
        value,
        next: Rect::new(value.right(), rect.y, side, rect.height),
    }
}

/// What a stepper shows. `pips` is the chosen index and the count; up to
/// seven choices get a mark each.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stepper<'a> {
    pub value: &'a str,
    pub pips: (usize, usize),
    pub previous: bool,
    pub next: bool,
    /// The arrow under the pointer: -1, 1 or neither.
    pub hover: i8,
    /// Drawn on the selected row.
    pub selected: bool,
}

pub fn stepper(canvas: &mut Canvas, theme: &Theme, rect: Rect, stepper: &Stepper) {
    let parts = stepper_parts(rect);
    let bg = if stepper.selected { theme.bg } else { theme.surface };
    canvas.rounded(rect, CONTROL_RADIUS, bg);
    for (part, enabled, direction) in [(parts.previous, stepper.previous, -1), (parts.next, stepper.next, 1)] {
        let colour = if !enabled {
            bg.mix(theme.muted, 0.28)
        } else if stepper.hover == direction {
            canvas.rounded(part, CONTROL_RADIUS, theme.hover);
            theme.fg
        } else {
            theme.muted
        };
        let c = part.center();
        let dx = CHEVRON_SCALE * f32::from(direction);
        let dy = CHEVRON_SCALE * 5.0;
        let points = [
            Point::new(c.x - 2.0 * dx, c.y - dy),
            Point::new(c.x + 3.0 * dx, c.y),
            Point::new(c.x - 2.0 * dx, c.y + dy),
        ];
        canvas.clipped(part, |canvas| canvas.line(&points, 2.2 * CHEVRON_SCALE, colour));
    }

    let (index, count) = stepper.pips;
    let pips = (1..=PIP_LIMIT).contains(&count);
    let mut label = parts.value;
    // The two line boxes are 27 and 33 units high in the 34-unit control.
    label.height = (label.height - if pips { 7.0 } else { 1.0 }).max(0.0);
    centered(canvas, label, stepper.value, STEP_STYLE, theme.fg);
    if pips {
        let pitch = PIP_WIDTH + PIP_GAP;
        let start = rect.center().x - (count as f32 * pitch - PIP_GAP) / 2.0;
        let y = rect.bottom() - PIP_BOTTOM - PIP_HEIGHT;
        canvas.clipped(parts.value, |canvas| {
            for i in 0..count {
                let pip = Rect::new(start + i as f32 * pitch, y, PIP_WIDTH, PIP_HEIGHT);
                let colour = if i == index { theme.accent } else { theme.line_strong };
                canvas.rounded(pip, PIP_HEIGHT / 2.0, colour);
            }
        });
    }
}

const SWITCH_INSET: f32 = 3.0;

pub fn switch(canvas: &mut Canvas, theme: &Theme, rect: Rect, on: bool) {
    let end = rect.height.min(rect.width).max(0.0) / 2.0;
    let x = if on { rect.right() - end } else { rect.x + end };
    canvas.rounded(rect, end, if on { theme.accent } else { theme.line_strong });
    let knob = Point::new(x, rect.center().y);
    canvas.circle(knob, (end - SWITCH_INSET).max(0.0), if on { theme.on_accent } else { WHITE });
}

const THUMB_RADIUS: f32 = 9.0;
const TRACK_HEIGHT: f32 = 5.0;

fn unit(fraction: f32) -> f32 {
    fraction.max(0.0).min(1.0)
}

fn slider_travel(rect: Rect) -> (f32, f32) {
    let width = rect.width.max(0.0);
    let radius = THUMB_RADIUS.min(width / 2.0);
    (rect.x + radius, width - radius * 2.0)
}

/// A slider's track in `rect`, its knob at `fraction` (0 to 1).
pub fn slider(canvas: &mut Canvas, theme: &Theme, rect: Rect, fraction: f32) {
    let (start, travel) = slider_travel(rect);
    let middle = rect.center().y;
    let x = start + travel * unit(fraction);
    let height = TRACK_HEIGHT.min(rect.height.max(0.0));
    let track = Rect::new(rect.x, middle - height / 2.0, rect.width, height);
    canvas.rounded(track, height / 2.0, theme.line_strong);
    let filled = Rect { width: x - rect.x, ..track };
    canvas.rounded(filled, height / 2.0, theme.accent);
    canvas.circle(Point::new(x, middle), THUMB_RADIUS.min(rect.width.min(rect.height).max(0.0) / 2.0), theme.fg);
}

/// The fraction a pointer at `x` means on the slider in `rect`.
pub fn slider_fraction(rect: Rect, x: f32) -> f32 {
    let (start, travel) = slider_travel(rect);
    if travel > 0.0 { unit((x - start) / travel) } else { 0.0 }
}

/// How a button looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonLook {
    Plain,
    /// A key binding: a button with a line around it.
    Key,
    /// Waiting for a key.
    Listening,
}

const BUTTON_STYLE: TextStyle = TextStyle::new(Face::SemiBold, 15.5);
const BUTTON_PADDING: f32 = 14.0;
const KEY_PADDING: f32 = 12.0;
const SLAB_STOP: f32 = 0.6;

fn listening(canvas: &mut Canvas, theme: &Theme, rect: Rect) {
    // The listening key has the same highlight as a tab, without the lean.
    let scale = canvas.scale();
    let top = theme.accent.mix(WHITE, SLAB_HIGHLIGHT);
    let first = (rect.y * scale).floor() as i32;
    let last = (rect.bottom() * scale).ceil() as i32;
    for row in first..last {
        let y = row as f32 / scale;
        let t = (y + 0.5 / scale - rect.y) / (rect.height * SLAB_STOP);
        let strip = Rect::new(rect.x, y, rect.width, 1.0 / scale);
        canvas.clipped(strip, |canvas| canvas.rounded(rect, CONTROL_RADIUS, top.mix(theme.accent, unit(t))));
    }
}

pub fn button(
    canvas: &mut Canvas, theme: &Theme, rect: Rect, label: &str, look: ButtonLook, hover: bool, selected: bool,
) {
    let colour = if look == ButtonLook::Listening {
        listening(canvas, theme, rect);
        theme.on_accent
    } else {
        let bg = if hover { theme.hover } else if selected { theme.bg } else { theme.surface };
        canvas.rounded(rect, CONTROL_RADIUS, bg);
        if look == ButtonLook::Key {
            canvas.outline(rect, CONTROL_RADIUS, BORDER, theme.line_strong);
        }
        theme.fg
    };
    let padding = if look == ButtonLook::Plain { BUTTON_PADDING } else { KEY_PADDING };
    let inner = Rect::new(rect.x + padding, rect.y, (rect.width - padding * 2.0).max(0.0), rect.height);
    centered(canvas, inner, label, BUTTON_STYLE, colour);
}

const METER_RADIUS: f32 = 2.5;

/// A thin bar filled to `fraction`.
pub fn meter(canvas: &mut Canvas, theme: &Theme, rect: Rect, fraction: f32, accent: bool) {
    canvas.rounded(rect, METER_RADIUS, theme.line_strong);
    let filled = Rect { width: rect.width * unit(fraction), ..rect };
    canvas.rounded(filled, METER_RADIUS, if accent { theme.accent } else { theme.fg });
}

const SEGMENT_RADIUS: f32 = 3.0;
const SEGMENT_GAP: f32 = 1.0;
const MARK_WIDTH: f32 = 3.0;
const MARK_EXTRA: f32 = 3.0;
const MARK_GAP: f32 = 2.0;
const MARK_RADIUS: f32 = 2.0;

/// The card's memory: its pools as segments from bright to dim, and a mark
/// at the target.
pub fn vram_bar(canvas: &mut Canvas, theme: &Theme, rect: Rect, vram: &Vram) {
    if !(rect.width >= MARK_WIDTH && rect.height > 0.0) {
        return;
    }
    // The pools and the driver's figure can come from different samples.
    let total: u128 = vram.pools.iter().map(|pool| u128::from(pool.bytes)).sum();
    let scale = total.max(u128::from(vram.budget.max(vram.used))).max(1);
    let position = |bytes: u128| rect.x + rect.width * (bytes.min(scale) as f32 / scale as f32);
    let limit = vram.target.filter(|&n| n > 0).unwrap_or(vram.budget);
    let warning = limit > 0 && vram.used > limit;
    let mark = position(u128::from(limit)).min(rect.right() - MARK_WIDTH);

    // Leave the marker's ring unpainted so it matches the panel under the bar.
    let paint = |canvas: &mut Canvas, left: f32, right: f32, colour| {
        if right <= left {
            return;
        }
        let span = Rect::new(left, rect.y, right - left, rect.height);
        canvas.clipped(span, |canvas| canvas.rounded(rect, SEGMENT_RADIUS, colour));
    };
    let span = |canvas: &mut Canvas, left: f32, right: f32, colour| {
        if limit > 0 {
            paint(canvas, left, right.min(mark - MARK_GAP), colour);
            paint(canvas, left.max(mark + MARK_WIDTH + MARK_GAP), right, colour);
        } else {
            paint(canvas, left, right, colour);
        }
    };

    let mut bytes = 0;
    let mut x = rect.x;
    for (i, pool) in vram.pools.iter().enumerate() {
        bytes += u128::from(pool.bytes);
        let end = position(bytes);
        let colour = if warning { theme.warn } else { segment_colour(theme, i, vram.pools.len()) };
        span(canvas, x, end - SEGMENT_GAP, colour);
        span(canvas, x.max(end - SEGMENT_GAP), end, theme.bg);
        x = end;
    }
    // The driver may report usage even when no pool breakdown is available.
    let used = position(u128::from(vram.used));
    span(canvas, x, used, if warning { theme.warn } else { theme.fg });
    span(canvas, x.max(used), rect.right(), theme.line_strong);
    if limit > 0 {
        let marker = Rect::new(mark, rect.y - MARK_EXTRA, MARK_WIDTH, rect.height + 2.0 * MARK_EXTRA);
        canvas.rounded(marker, MARK_RADIUS, theme.accent);
    }
}

/// The colour of segment `index` of `count`, for a legend beside the bar.
pub fn segment_colour(theme: &Theme, index: usize, count: usize) -> Rgb {
    const SHADES: [f32; 6] = [1.0, 0.78, 0.60, 0.46, 0.35, 0.26];
    let i = index.min(count.saturating_sub(1)).min(SHADES.len() - 1);
    theme.bg.mix(theme.fg, SHADES[i])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Pool, Size};

    #[test]
    fn stepper_parts_tile_the_control_even_when_narrow() {
        for width in [0.0, 25.0, 68.0, 232.0] {
            let rect = Rect::new(7.5, 20.0, width, 34.0);
            let parts = stepper_parts(rect);
            let regions = [parts.previous, parts.value, parts.next];
            assert_eq!(parts.previous.x, rect.x);
            assert_eq!(parts.previous.right(), parts.value.x);
            assert_eq!(parts.value.right(), parts.next.x);
            assert_eq!(parts.next.right(), rect.right());
            for region in regions {
                assert_eq!((region.y, region.height), (rect.y, rect.height));
                assert!(region.width >= 0.0);
            }
        }
    }

    #[test]
    fn slider_tracks_the_thumb_and_clamps_during_drag() {
        let rect = Rect::new(10.5, 10.0, 164.0, 24.0);
        let (start, travel) = slider_travel(rect);
        for fraction in [0.0, 0.25, 0.5, 0.73, 1.0] {
            let x = start + travel * fraction;
            assert!((slider_fraction(rect, x) - fraction).abs() < 1e-6);
        }
        assert_eq!(slider_fraction(rect, -100.0), 0.0);
        assert_eq!(slider_fraction(rect, 500.0), 1.0);
        assert_eq!(slider_fraction(rect, f32::NAN), 0.0);
        assert_eq!(slider_fraction(Rect::default(), 10.0), 0.0);
    }

    #[test]
    fn vram_fits_all_pools_even_when_the_sum_exceeds_the_counter_range() {
        let theme = Theme::EMBER;
        let mut canvas = Canvas::new(Size::new(120.0, 20.0), 1.0, theme.panel);
        let bar = Rect::new(10.0, 6.0, 100.0, 8.0);
        let pool = Pool { name: String::new(), bytes: u64::MAX };
        let vram = Vram { budget: u64::MAX, pools: vec![pool; 2], ..Vram::default() };
        vram_bar(&mut canvas, &theme, bar, &vram);
        let picture = canvas.finish(0.0);
        for row in picture.pixels.chunks_exact(120) {
            assert!(row[..10].iter().chain(&row[110..]).all(|&pixel| pixel == theme.panel.0));
        }
        let middle = &picture.pixels[10 * 120..];
        assert_eq!(middle[20], theme.fg.0);
        assert_eq!(middle[58], theme.panel.0);
        assert_eq!(middle[60], theme.accent.0);
        assert_eq!(middle[90], segment_colour(&theme, 1, 2).0);
    }

    #[test]
    fn over_target_usage_without_pools_keeps_the_marker_and_gap() {
        let theme = Theme::EMBER;
        let mut canvas = Canvas::new(Size::new(100.0, 16.0), 1.0, theme.bg);
        let vram = Vram { budget: 100, target: Some(50), used: 80, pools: vec![] };
        vram_bar(&mut canvas, &theme, Rect::new(0.0, 4.0, 100.0, 8.0), &vram);
        let picture = canvas.finish(0.0);
        let row = &picture.pixels[8 * 100..];
        assert_eq!(row[30], theme.warn.0);
        assert_eq!(row[49], theme.bg.0);
        assert_eq!(row[51], theme.accent.0);
        assert_eq!(row[54], theme.bg.0);
        assert_eq!(row[79], theme.warn.0);
        assert_eq!(row[80], theme.line_strong.0);
    }
}
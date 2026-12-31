// Lưu Ly Desktop 3.6.2 build 1 · modified 2026-12-31. See LUULY.md.
// Lưu Ly Desktop 3.6.2 · modified 2026-12-31. See LUULY.md.
// Lưu Ly Desktop 3.6.1 · modified 2026-12-31. See LUULY.md.
// Lưu Ly Desktop 3.6.0 · modified 2026-12-31. See LUULY.md.
// Lưu Ly Desktop 3.5.0 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.4.3 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.4.2 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.2 · modified 2026-12-29. See LUULY.md.
// Lưu Ly Desktop 3.0 · modified 2026-12-29. See LUULY.md.
//! A piece of glass: backdrop, tint, rim, shadow and content that all follow one shape.
//!
//! The shape is five numbers in one property set. Springs run on those numbers inside the
//! compositor, and everything else is an expression of them, so no part can lag behind another.
use crate::effect::Effect;
use crate::gfx::Gfx;
use smooth_motion::{Animated, Spring};
use smooth_shapes::color::{Color, Palette};
use smooth_shapes::{rect, Rect};
use smooth_shapes::optics::{self, Band};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Foundation::{IReference, PropertyValue, TimeSpan};
use windows::Graphics::Effects::IGraphicsEffectSource;
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

pub fn ui_color(c: Color) -> windows::UI::Color {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    windows::UI::Color { A: q(c.a), R: q(c.r), G: q(c.g), B: q(c.b) }
}
pub fn single(v: f32) -> Result<IReference<f32>> {
    PropertyValue::CreateSingle(v)?.cast()
}
pub fn span(d: Duration) -> TimeSpan {
    TimeSpan { Duration: (d.as_nanos() / 100) as i64 }
}

/// How the glass is made; shared by all pieces on one screen.
#[derive(Clone)]
pub enum Backdrop {
    /// What is behind the window, blurred live by the compositor.
    Live,
    /// The wallpaper, blurred once. Placed at the origin of the overlay.
    Wallpaper(CompositionSurfaceBrush, u32, u32),
    Solid,
}

pub struct GlassStyle {
    pub backdrop: Backdrop,
    pub shadow: CompositionNineGridBrush,
    pub shadow_reach: f32,
    /// True per-pixel transparency, independent of host backdrop blur.
    pub through: bool,
    pub blur: f32,
    lens: Vec<EdgeBrush>,
}

impl GlassStyle {
    pub fn new(gfx: &Rc<Gfx>, backdrop: Backdrop, scale: f32, strength: f32) -> Result<GlassStyle> {
        let (reach, corner) = ((34.0 * scale).round(), (22.0 * scale).round());
        let inset = reach + corner;
        let n = (inset * 2.0) as u32 + 2;
        let px = shadow_pixels(n, reach, corner, strength);
        let layer = gfx.layer()?;
        layer.paint(n as f32, n as f32, 1.0, |p| p.raw(n, n, &px))?;
        layer.stretch()?;
        let nine = gfx.compositor.CreateNineGridBrush()?;
        nine.SetInsets(inset)?;
        nine.SetSource(layer.brush())?;
        Ok(GlassStyle { backdrop, shadow: nine, shadow_reach: reach, through: false, blur: 0.40, lens: Vec::new() })
    }
}

/// One feather mask per direction and monitor.
/// Reused by every surface. Only the narrow bands touch the backdrop twice.
struct EdgeBrush {
    band: Band,
    mask: CompositionLinearGradientBrush,
}

impl GlassStyle {
    pub fn refraction(&mut self, gfx: &Gfx, scale: f32, depth: f32) -> Result<()> {
        self.lens.clear();
        if depth <= 0. || matches!(self.backdrop, Backdrop::Solid) { return Ok(()); }
        let c = &gfx.compositor;
        let mut next = Vec::with_capacity(4);
        for band in optics::bands(scale, depth) {
            let mask = c.CreateLinearGradientBrush()?;
            let a = if band.far { 1. } else { 0. };
            let axis = |q| if band.across_x { Vector2 { X:q, Y:0. } } else { Vector2 { X:0., Y:q } };
            mask.SetStartPoint(axis(a))?;
            mask.SetEndPoint(axis(1.-a))?;
            let stops = mask.ColorStops()?;
            for (at, alpha) in [(0.,1.),(0.18,0.98),(0.48,0.72),(0.77,0.18),(1.,0.)] {
                stops.Append(&c.CreateColorGradientStopWithOffsetAndColor(at, ui_color(Color::WHITE.alpha(alpha)))?)?;
            }
            next.push(EdgeBrush { band, mask });
        }
        self.lens = next;
        Ok(())
    }
}

fn shadow_pixels(n: u32, reach: f32, corner: f32, strength: f32) -> Vec<u8> {
    let half = n as f32 / 2.0;
    let edge = half - reach;
    let mut out = Vec::with_capacity((n * n * 4) as usize);
    for y in 0..n {
        for x in 0..n {
            let (px, py) = ((x as f32 + 0.5 - half).abs(), (y as f32 + 0.5 - half).abs());
            let (qx, qy) = (px - edge + corner, py - edge + corner);
            let d = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - corner;
            // A wide soft fall-off plus a tight contact shadow.
            let soft = (1.0 - (d / reach + 0.12).clamp(0.0, 1.0)).powi(3) * 0.62;
            let tight = (1.0 - (d / (reach * 0.22)).clamp(0.0, 1.0)).powi(2) * 0.30;
            // Do not fill a transparent window with the opaque interior of its shadow.
            let outside = ((d + 1.0) * 0.75).clamp(0.0, 1.0);
            let a = ((soft + tight) * strength * outside).clamp(0.0, 1.0);
            out.extend_from_slice(&[0, 0, 0, (a * 255.0).round() as u8]);
        }
    }
    out
}

/// Where a piece of glass is, in physical pixels of its overlay. `ax`/`ay` say which point of it
/// stays put while it grows: `(0.5, 1.0)` is the middle of the bottom edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub rect: Rect,
    pub radius: f32,
}

pub struct Glass {
    gfx: Rc<Gfx>,
    pub root: ContainerVisual,
    props: CompositionPropertySet,
    backdrop: SpriteVisual,
    tint: SpriteVisual,
    shadow: SpriteVisual,
    rim: ShapeVisual,
    /// Clipped to the shape; its origin is the overlay's origin.
    pub content: ContainerVisual,
    /// Not clipped; its origin is the overlay's origin too.
    pub above: ContainerVisual,
    anchor: Cell<(f32, f32)>,
    values: RefCell<[Animated; 5]>,
    visible: Cell<bool>,
    pressed: Cell<bool>,
    lifted: Cell<f32>,
    fade_until: Cell<Option<Instant>>,
    /// Blurs what other glass of the same window shows underneath.
    frost: RefCell<Option<SpriteVisual>>,
    highlight: RefCell<Option<CompositionLinearGradientBrush>>,
    last_light: Cell<Option<(Instant, f32, f32)>>,
    sweep: RefCell<Option<Vector2KeyFrameAnimation>>,
    reflection: RefCell<Option<(SpriteVisual, CompositionLinearGradientBrush)>>,
    lens: RefCell<Option<ContainerVisual>>,
}

const NAMES: [&HSTRING; 5] = [h!("px"), h!("py"), h!("w"), h!("h"), h!("r")];

impl Glass {
    pub fn new(gfx: &Rc<Gfx>, overlay: (f32, f32)) -> Result<Glass> {
        let c = &gfx.compositor;
        let props = c.CreatePropertySet()?;
        for n in NAMES.iter().chain(&[h!("ax"), h!("ay")]) {
            props.InsertScalar(n, 0.0)?;
        }
        let expr = |e: &HSTRING| -> Result<ExpressionAnimation> {
            let x = c.CreateExpressionAnimationWithExpression(e)?;
            x.SetReferenceParameter(h!("g"), &props)?;
            Ok(x)
        };
        const POS: &str = "Vector2(g.px - g.w * g.ax, g.py - g.h * g.ay)";
        let pos2 = expr(&HSTRING::from(POS))?;
        let pos3 = expr(&HSTRING::from("Vector3(g.px - g.w * g.ax, g.py - g.h * g.ay, 0)"))?;
        let size = expr(h!("Vector2(g.w, g.h)"))?;
        let radius = expr(h!("Vector2(Min(g.r, g.h / 2), Min(g.r, g.h / 2))"))?;

        let geo = c.CreateRoundedRectangleGeometry()?;
        geo.StartAnimation(h!("Offset"), &pos2)?;
        geo.StartAnimation(h!("Size"), &size)?;
        geo.StartAnimation(h!("CornerRadius"), &radius)?;

        let root = c.CreateContainerVisual()?;
        let shadow = c.CreateSpriteVisual()?;
        let body = c.CreateContainerVisual()?;
        body.SetSize(Vector2 { X: overlay.0, Y: overlay.1 })?;
        body.SetClip(&c.CreateGeometricClipWithGeometry(&geo)?)?;
        let (backdrop, tint) = (c.CreateSpriteVisual()?, c.CreateSpriteVisual()?);
        for v in [&backdrop, &tint] {
            v.StartAnimation(h!("Offset"), &pos3)?;
            v.StartAnimation(h!("Size"), &size)?;
            body.Children()?.InsertAtTop(v)?;
        }
        let content = c.CreateContainerVisual()?;
        body.Children()?.InsertAtTop(&content)?;
        let above = c.CreateContainerVisual()?;

        let rim = c.CreateShapeVisual()?;
        rim.SetSize(Vector2 { X: overlay.0, Y: overlay.1 })?;
        let line = c.CreateRoundedRectangleGeometry()?;
        line.StartAnimation(h!("Offset"), &expr(h!("Vector2(g.px - g.w * g.ax + 0.5, g.py - g.h * g.ay + 0.5)"))?)?;
        line.StartAnimation(h!("Size"), &expr(h!("Vector2(Max(g.w - 1, 0), Max(g.h - 1, 0))"))?)?;
        line.StartAnimation(h!("CornerRadius"), &expr(h!("Vector2(Min(g.r, g.h / 2) - 0.5, Min(g.r, g.h / 2) - 0.5)"))?)?;
        let shape = c.CreateSpriteShapeWithGeometry(&line)?;
        shape.SetStrokeThickness(1.0)?;
        rim.Shapes()?.Append(&shape)?;

        let kids = root.Children()?;
        kids.InsertAtTop(&shadow)?;
        kids.InsertAtTop(&body)?;
        kids.InsertAtTop(&rim)?;
        kids.InsertAtTop(&above)?;
        root.SetIsVisible(false)?;
        Ok(Glass {
            gfx: gfx.clone(),
            root,
            props,
            backdrop,
            tint,
            shadow,
            rim,
            content,
            above,
            anchor: Cell::new((0.0, 0.0)),
            values: RefCell::new([Animated::new(0.0); 5]),
            visible: Cell::new(false),
            pressed: Cell::new(false),
            lifted: Cell::new(0.0),
            fade_until: Cell::new(None),
            frost: RefCell::new(None),
            highlight: RefCell::new(None),
            last_light: Cell::new(None),
            sweep: RefCell::new(None),
            reflection: RefCell::new(None),
            lens: RefCell::new(None),
        })
    }

    /// For glass that lies on other glass. The live backdrop only knows what is behind the window, so
    /// without this the text underneath would shine through. Call it before `style`.
    pub fn over(&self) -> Result<()> {
        let v = self.gfx.compositor.CreateSpriteVisual()?;
        v.StartAnimation(h!("Offset"), &self.expr(h!("Vector3(g.px - g.w * g.ax, g.py - g.h * g.ay, 0)"))?)?;
        v.StartAnimation(h!("Size"), &self.expr(h!("Vector2(g.w, g.h)"))?)?;
        self.backdrop.Parent()?.Children()?.InsertAbove(&v, &self.backdrop)?;
        self.frost.replace(Some(v));
        Ok(())
    }
    /// A formula in which `g` is the shape.
    fn expr(&self, e: &HSTRING) -> Result<ExpressionAnimation> {
        let x = self.gfx.compositor.CreateExpressionAnimationWithExpression(e)?;
        x.SetReferenceParameter(h!("g"), &self.props)?;
        Ok(x)
    }

    pub fn refracting(&self) -> bool { self.lens.borrow().is_some() }

    // Build the complete layer detached. If an effect is unsupported, leave
    // the normal backdrop and all input/content layers intact.
    fn rim_lens(&self, style: &GlassStyle) -> Result<()> {
        let c = &self.gfx.compositor;
        let layer = c.CreateContainerVisual()?;
        let extent = self.rim.Size()?;
        let expr = |s: String| self.expr(&HSTRING::from(s));
        for edge in &style.lens {
            let Band { width, across_x, far, matrix: [xx, _, _, yy, dx, dy] } = edge.band;
            let v = c.CreateSpriteVisual()?;
            let x = if across_x && far { format!("g.px + g.w * (1 - g.ax) - {width}") } else { "g.px - g.w * g.ax".into() };
            let y = if !across_x && far { format!("g.py + g.h * (1 - g.ay) - {width}") } else { "g.py - g.h * g.ay".into() };
            let size = if across_x { format!("Vector2({width},g.h)") } else { format!("Vector2(g.w,{width})") };
            v.StartAnimation(h!("Offset"), &expr(format!("Vector3({x},{y},0)"))?)?;
            v.StartAnimation(h!("Size"), &expr(size)?)?;
            let masked = c.CreateMaskBrush()?;
            masked.SetMask(&edge.mask)?;
            if matches!(style.backdrop, Backdrop::Live) {
                // Redirect just the inner part of each strip from our own
                // backdrop visual. Stretching that sample across the band
                // yields the same mapping as the wallpaper transform. Never
                // sample the output layer or send pixels back to the CPU.
                let region = c.CreateVisualSurface()?;
                region.SetSourceVisual(&self.backdrop)?;
                let u = if across_x && far { format!("g.w - {width}") } else { format!("{}", -dx / xx) };
                let v0 = if !across_x && far { format!("g.h - {width}") } else { format!("{}", -dy / yy) };
                let sample = if across_x { format!("Vector2({}, Max(1,g.h))",width/xx) }
                             else { format!("Vector2(Max(1,g.w), {})",width/yy) };
                region.StartAnimation(h!("SourceOffset"), &expr(format!("Vector2({u},{v0})"))?)?;
                region.StartAnimation(h!("SourceSize"), &expr(sample)?)?;
                let b = c.CreateSurfaceBrushWithSurface(&region)?;
                b.SetStretch(CompositionStretch::Fill)?;
                masked.SetSource(&b)?;
            } else if let Backdrop::Wallpaper(base, w, h) = &style.backdrop {
                // Native pixels -> monitor pixels -> strip-local lens.
                // The texture stays anchored to the desktop as the panel moves.
                let b = c.CreateSurfaceBrushWithSurface(&base.Surface()?)?;
                b.SetStretch(CompositionStretch::None)?;
                b.SetHorizontalAlignmentRatio(0.)?;
                b.SetVerticalAlignmentRatio(0.)?;
                b.SetScale(Vector2 { X: extent.X * xx / *w as f32, Y: extent.Y * yy / *h as f32 })?;
                b.StartAnimation(h!("Offset"), &expr(format!("Vector2({dx} - ({x}) * {xx}, {dy} - ({y}) * {yy})"))?)?;
                masked.SetSource(&b)?;
            }
            if style.through {
                // The edge must still transmit the window beneath it.
                v.SetOpacity(0.55)?;
            }
            v.SetBrush(&masked)?;
            layer.Children()?.InsertAtTop(&v)?;
        }
        self.tint.Parent()?.Children()?.InsertBelow(&layer, &self.tint)?;
        self.lens.replace(Some(layer));
        Ok(())
    }

    pub fn style(&self, s: &GlassStyle, p: &Palette) -> Result<()> {
        self.style_for(s, p, false)
    }

    /// Long text needs an optically diffuse surface even when the rail is clear.
    pub fn style_for(&self, s: &GlassStyle, original: &Palette, reading: bool) -> Result<()> {
        let frost = reading && original.liquid && (s.through || matches!(s.backdrop, Backdrop::Live));
        let through = s.through && !frost;
        let mut palette = *original;
        if reading && original.liquid {
            let floor = if palette.dark { 0.54 } else { 0.66 };
            palette.tint.0.a = palette.tint.0.a.max(floor);
            palette.tint.1.a = palette.tint.1.a.max(floor + 0.08);
        }
        let p = &palette;
        let source = if frost { &Backdrop::Live } else { &s.backdrop };
        let blur=s.blur.clamp(0.,1.);
        let sigma=s.shadow_reach * (0.71 * blur * blur);
        // Keep a reading floor only on the settings surface. The rest of
        // the dock can transition all the way to a clear centre.
        let sigma=if frost { (sigma + s.shadow_reach*0.21).min(50.) } else { sigma.min(50.) };
        let blend=if !frost && matches!(source,Backdrop::Live) {
            (blur*3.5).min(1.)
        } else { 1. };
        self.backdrop.SetOpacity(blend)?;
        if let Some(layer) = self.lens.take() {
            self.tint.Parent()?.Children()?.Remove(&layer)?;
        }
        let c = &self.gfx.compositor;
        self.backdrop.SetIsVisible(!through)?;
        match source {
            _ if through => {
                // In particular, never substitute an opaque host brush when
                // the user chooses Clear and the wallpaper has not loaded.
                self.backdrop.SetBrush(&c.CreateColorBrushWithColor(ui_color(Color::WHITE.alpha(0.)))?)?;
            }
            Backdrop::Live => {
                let apply = || -> Result<()> {
                    let behind = c.CreateHostBackdropBrush()?;
                    let src = CompositionEffectSourceParameter::Create(h!("behind"))?;
                    let input = src.cast::<IGraphicsEffectSource>()?;
                    let diffuse = if sigma>0.25 {
                        Effect::blur(input, sigma).cast::<IGraphicsEffectSource>()?
                    } else { input };
                    let fx = Effect::saturation(diffuse, if p.liquid { 1.24 } else if p.dark { 1.55 } else { 1.35 });
                    let brush = c.CreateEffectFactory(&fx)?.CreateBrush()?;
                    brush.SetSourceParameter(h!("behind"), &behind)?;
                    self.backdrop.SetBrush(&brush)
                };
                if apply().is_err() {
                    // Software rendering and remote sessions may reject the effect graph.
                    self.backdrop.SetBrush(&c.CreateColorBrushWithColor(ui_color(p.solid))?)?;
                }
            }
            Backdrop::Wallpaper(b, ..) => {
                let apply=|| -> Result<()> {
                    if sigma<0.25 { return self.backdrop.SetBrush(b); }
                    let src=CompositionEffectSourceParameter::Create(h!("wall"))?;
                    let fx=Effect::blur(src.cast::<IGraphicsEffectSource>()?,sigma);
                    let brush=c.CreateEffectFactory(&fx)?.CreateBrush()?;
                    brush.SetSourceParameter(h!("wall"),b)?;
                    self.backdrop.SetBrush(&brush)
                };
                if apply().is_err() { self.backdrop.SetBrush(b)?; }
            },
            Backdrop::Solid => self.backdrop.SetBrush(&c.CreateColorBrushWithColor(ui_color(p.solid))?)?,
        }
        if let Some(f) = &*self.frost.borrow() {
            let live = !through && matches!(source, Backdrop::Live);
            if live {
                let src = CompositionEffectSourceParameter::Create(h!("below"))?;
                let brush = c.CreateEffectFactory(&Effect::blur(src.cast::<IGraphicsEffectSource>()?, s.shadow_reach * 0.6))?.CreateBrush()?;
                brush.SetSourceParameter(h!("below"), &c.CreateBackdropBrush()?)?;
                f.SetBrush(&brush)?;
            }
            f.SetIsVisible(live)?;
        }
        // The wallpaper is drawn as if the sprite were the whole screen.
        let expr = |e: &HSTRING| self.expr(e);
        if let Backdrop::Wallpaper(..) = source {
            self.backdrop.StopAnimation(h!("Offset"))?;
            self.backdrop.StopAnimation(h!("Size"))?;
            self.backdrop.SetOffset(Vector3::default())?;
            self.backdrop.SetSize(self.rim.Size()?)?;
        } else {
            self.backdrop.StartAnimation(h!("Offset"), &expr(h!("Vector3(g.px - g.w * g.ax, g.py - g.h * g.ay, 0)"))?)?;
            self.backdrop.StartAnimation(h!("Size"), &expr(h!("Vector2(g.w, g.h)"))?)?;
        }
        if p.liquid && !s.lens.is_empty() {
            let _ = self.rim_lens(s);
        }
        let tint = c.CreateLinearGradientBrush()?;
        tint.SetStartPoint(Vector2 { X: 0.0, Y: 0.0 })?;
        tint.SetEndPoint(Vector2 { X: 0.0, Y: 1.0 })?;
        // Specular highlights are gradient stops on existing compositor
        // brushes. No screen captures, extra blur passes or frame callbacks.
        if p.liquid {
            tint.SetEndPoint(Vector2 { X: 0.28, Y: 1.0 })?;
            for (at, color) in [
                (0., p.tint.0.mix(Color::WHITE, 0.24).alpha(p.tint.0.a)),
                (0.08, p.tint.0),
                (0.60, p.tint.1.alpha(p.tint.0.a)),
                (0.94, p.tint.1),
            ] {
                tint.ColorStops()?.Append(&c.CreateColorGradientStopWithOffsetAndColor(at, ui_color(color))?)?;
            }
        } else {
            tint.ColorStops()?.Append(&c.CreateColorGradientStopWithOffsetAndColor(0., ui_color(p.tint.0))?)?;
        }
        tint.ColorStops()?.Append(&c.CreateColorGradientStopWithOffsetAndColor(1.0, ui_color(p.tint.1))?)?;
        self.tint.SetBrush(&tint)?;

        // A feathered specular band under the foreground. The compositor
        // interpolates the light position, without redrawing the bitmap.
        self.last_light.set(None);
        self.sweep.take();
        if let Some((old, _)) = self.reflection.take() {
            self.tint.Parent()?.Children()?.Remove(&old)?;
        }
        if p.liquid {
            let v = c.CreateSpriteVisual()?;
            v.StartAnimation(h!("Offset"), &expr(h!("Vector3(g.px - g.w * g.ax, g.py - g.h * g.ay, 0)"))?)?;
            v.StartAnimation(h!("Size"), &expr(h!("Vector2(g.w, g.h)"))?)?;
            let light = c.CreateLinearGradientBrush()?;
            light.SetStartPoint(Vector2 { X: -0.39, Y: -0.22 })?;
            light.SetEndPoint(Vector2 { X: 0.73, Y: 0.32 })?;
            for (at, alpha) in [(0.,0.), (0.25,0.012), (0.43,0.072), (0.50,0.128), (0.53,0.085), (0.69,0.013), (1.,0.)] {
                light.ColorStops()?.Append(&c.CreateColorGradientStopWithOffsetAndColor(at, ui_color(Color::WHITE.alpha(alpha)))?)?;
            }
            v.SetBrush(&light)?;
            self.tint.Parent()?.Children()?.InsertAbove(&v, &self.tint)?;
            self.reflection.replace(Some((v, light.clone())));
            // One shared vector keeps both ends parallel even on rapid direction changes.
            let connect = || -> Result<Vector2KeyFrameAnimation> {
                self.props.InsertVector2(h!("lightPos"), Vector2 { X: -0.39, Y: -0.22 })?;
                light.StartAnimation(h!("StartPoint"), &self.expr(h!("g.lightPos"))?)?;
                light.StartAnimation(h!("EndPoint"), &self.expr(h!("g.lightPos + Vector2(1.12, 0.54)"))?)?;
                let sweep = c.CreateVector2KeyFrameAnimation()?;
                let ease = c.CreateCubicBezierEasingFunction(Vector2 { X: 0.18, Y: 0.62 }, Vector2 { X: 0.28, Y: 1. })?;
                sweep.InsertExpressionKeyFrameWithEasingFunction(1., h!("dest"), &ease)?;
                Ok(sweep)
            };
            self.sweep.replace(connect().ok());
        }

        let rim = c.CreateLinearGradientBrush()?;
        rim.SetStartPoint(Vector2 { X: 0.0, Y: 0.0 })?;
        rim.SetEndPoint(Vector2 { X: 0.0, Y: 1.0 })?;
        rim.ColorStops()?.Append(&c.CreateColorGradientStopWithOffsetAndColor(0.0, ui_color(p.rim))?)?;
        if p.liquid {
            rim.SetEndPoint(Vector2 { X: 0.42, Y: 1.0 })?;
            for (at, alpha) in [(0.13, 0.72), (0.34, 0.18), (0.60, 0.33), (0.82, 0.94), (1., 0.48)] {
                rim.ColorStops()?.Append(&c.CreateColorGradientStopWithOffsetAndColor(at, ui_color(p.rim.alpha(p.rim.a * alpha)))?)?;
            }
        } else {
            rim.ColorStops()?.Append(&c.CreateColorGradientStopWithOffsetAndColor(1.0, ui_color(p.rim.alpha(p.rim.a * 0.3)))?)?;
        }
        let stroke = self.rim.Shapes()?.GetAt(0)?.cast::<CompositionSpriteShape>()?;
        stroke.SetStrokeThickness(if p.liquid { 1.55 } else { 1. })?;
        stroke.SetStrokeBrush(&rim)?;

        self.highlight.replace(p.liquid.then_some(rim));
        self.shadow.SetBrush(&s.shadow)?;
        let r = s.shadow_reach;
        self.shadow.StartAnimation(h!("Offset"), &expr(&HSTRING::from(format!("Vector3(g.px - g.w * g.ax - {r}, g.py - g.h * g.ay - {r} + {}, 0)", (r * 0.18).round())))?)?;
        self.shadow.StartAnimation(h!("Size"), &expr(&HSTRING::from(format!("Vector2(g.w + {}, g.h + {})", r * 2.0, r * 2.0)))?)
    }

    pub fn light_ready(&self) -> bool { self.sweep.borrow().is_some() }
    /// Reuse the compositor curve, inheriting the current offset on each retarget.
    pub fn glint(&self, x: f32, y: f32, time: Duration) -> Result<()> {
        if time.is_zero() { return Ok(()); }
        let sweep = self.sweep.borrow();
        let Some(a) = sweep.as_ref() else { return Ok(()) };
        let x = x.clamp(0., 1.);
        let y = y.clamp(0., 1.);
        let now = Instant::now();
        if let Some((last, px, py)) = self.last_light.get() {
            let distance = (x-px).abs().max((y-py).abs());
            if distance < 0.004 || (distance < 0.07 && now.duration_since(last) < Duration::from_millis(7)) {
                return Ok(());
            }
        }
        a.SetVector2Parameter(h!("dest"), Vector2 { X: x - 0.56, Y: y - 0.27 })?;
        a.SetDuration(span(time))?;
        self.props.StartAnimation(h!("lightPos"), a)?;
        self.last_light.set(Some((now, x, y)));
        Ok(())
    }
    /// A subtle travelling reflection on the existing rim. Optional on
    /// compositors with limited brush animation support. No extra blur pass.
    pub fn shine(&self, time: Duration, opening: bool) {
        if time.is_zero() { return; }
        let _ = self.glint(if opening { 0.64 } else { 0.12 }, if opening { 0.22 } else { 0.83 }, time);
        let highlight = self.highlight.borrow();
        let Some(brush) = highlight.as_ref() else { return };
        let animate = || -> Result<()> {
            let c = &self.gfx.compositor;
            let a = c.CreateVector2KeyFrameAnimation()?;
            let d = if opening { 0.31 } else { -0.26 };
            let curve = c.CreateCubicBezierEasingFunction(Vector2 { X: 0.32, Y: 0. }, Vector2 { X: 0.5, Y: 1. })?;
            a.InsertKeyFrameWithEasingFunction(0.42, Vector2 { X: d, Y: 0. }, &curve)?;
            a.InsertKeyFrameWithEasingFunction(1., Vector2::default(), &curve)?;
            a.SetDuration(span(time))?;
            brush.StartAnimation(h!("StartPoint"), &a)
        };
        let _ = animate();
    }

    pub fn resize_overlay(&self, w: f32, h: f32) -> Result<()> {
        let s = Vector2 { X: w, Y: h };
        self.rim.SetSize(s)?;
        self.content.Parent()?.cast::<Visual>()?.SetSize(s)
    }

    /// Tie content of size `w`×`h` to the resting point: while the glass grows from its bottom
    /// edge the content stays on that edge and is only uncovered.
    pub fn pin(&self, v: &ContainerVisual, w: f32, h: f32) -> Result<()> {
        v.SetSize(Vector2 { X: w, Y: h })?;
        let x = self.gfx.compositor.CreateExpressionAnimationWithExpression(&HSTRING::from(format!("Vector3(g.px - {w} * g.ax, g.py - {h} * g.ay, 0)")))?;
        x.SetReferenceParameter(h!("g"), &self.props)?;
        v.StartAnimation(h!("Offset"), &x)
    }

    /// Keep the two ends of Start attached to the *current* glass, even
    /// while its spring is travelling to a different height. Both sprites
    /// use the same painted surface. The grid fills only the space between.
    pub fn start_edges(&self, chrome: &crate::gfx::Layer, grid: &ContainerVisual, height: f32) -> Result<SpriteVisual> {
        let c = &self.gfx.compositor;
        let size = chrome.visual.Size()?;
        let split = (size.Y * 0.5).round();
        let footer = c.CreateSpriteVisual()?;
        footer.SetSize(size)?;
        footer.SetBrush(chrome.brush())?;
        footer.SetClip(&c.CreateInsetClipWithInsets(0., split, 0., 0.)?)?;
        chrome.visual.SetClip(&c.CreateInsetClipWithInsets(0., 0., 0., size.Y - split)?)?;
        // Page::anchor is pinned to the final height, at the dock's
        // fractional anchor. Cancel the difference separately at each end.
        let head = format!("({height} - g.h) * g.ay");
        let top = grid.Offset()?.Y;
        chrome.visual.StartAnimation(h!("Offset.Y"), &self.expr(&HSTRING::from(head.as_str()))?)?;
        footer.StartAnimation(h!("Offset.Y"), &self.expr(&HSTRING::from(format!("(g.h - {height}) * (1 - g.ay)")))?)?;
        grid.StartAnimation(h!("Offset.Y"), &self.expr(&HSTRING::from(format!("{top} + {head}")))?)?;
        let clip = grid.Clip()?.cast::<InsetClip>()?;
        clip.StartAnimation(h!("BottomInset"), &self.expr(&HSTRING::from(format!("Max(0, {height} - g.h)")))?)?;
        Ok(footer)
    }

    fn numbers(&self, s: Shape) -> [f32; 5] {
        let (ax, ay) = self.anchor.get();
        [s.rect.x + s.rect.w * ax, s.rect.y + s.rect.h * ay, s.rect.w, s.rect.h, s.radius]
    }

    /// Change the resting point without moving anything.
    pub fn set_anchor(&self, ax: f32, ay: f32) -> Result<()> {
        if self.anchor.get() == (ax, ay) {
            return Ok(());
        }
        let now = Instant::now();
        let shape = self.shape(now);
        self.anchor.set((ax, ay));
        self.props.InsertScalar(h!("ax"), ax)?;
        self.props.InsertScalar(h!("ay"), ay)?;
        self.move_to(shape, None)
    }

    /// Head for a shape. `None` jumps there.
    pub fn move_to(&self, s: Shape, spring: Option<Spring>) -> Result<()> {
        let now = Instant::now();
        let target = self.numbers(s);
        let mut vals = self.values.borrow_mut();
        for (i, a) in vals.iter_mut().enumerate() {
            if a.target() == target[i] && (spring.is_some() || a.settled(now)) {
                continue;
            }
            drive(&self.gfx.compositor, &self.props, NAMES[i], a, target[i], spring, now)?;
        }
        Ok(())
    }
    /// Where it is on screen right now.
    pub fn shape(&self, now: Instant) -> Shape {
        let v = self.values.borrow();
        let [px, py, w, h, r] = [0, 1, 2, 3, 4].map(|i| v[i].value(now));
        let (ax, ay) = self.anchor.get();
        Shape { rect: rect(px - w * ax, py - h * ay, w, h), radius: r }
    }
    pub fn target(&self) -> Shape {
        let v = self.values.borrow();
        let [px, py, w, h, r] = [0, 1, 2, 3, 4].map(|i| v[i].target());
        let (ax, ay) = self.anchor.get();
        Shape { rect: rect(px - w * ax, py - h * ay, w, h), radius: r }
    }
    /// How long until nothing of it is more than a pixel from where it belongs.
    pub fn left(&self, now: Instant) -> Duration {
        self.values.borrow().iter().map(|v| v.left(now, 1.0)).max().unwrap_or_default()
    }
    pub fn settled(&self, now: Instant) -> bool {
        self.values.borrow().iter().all(|v| v.settled(now))
    }
    pub fn visible(&self) -> bool {
        self.visible.get()
    }
    pub fn show(&self) -> Result<()> {
        self.visible.set(true);
        self.fade_until.set(None);
        self.root.SetIsVisible(true)?;
        fade(&self.root, None, 1.0, Duration::ZERO, Duration::ZERO)?;
        scale(&self.root, None, 1.0, None, Duration::ZERO)
    }
    pub fn hide(&self) -> Result<()> {
        self.visible.set(false);
        self.fade_until.set(None);
        self.root.SetIsVisible(false)
    }
    /// Give way a little under the finger.
    pub fn press(&self, down: bool, on: Option<Spring>) -> Result<()> {
        if self.pressed.replace(down) == down {
            return Ok(());
        }
        let r = self.target().rect;
        self.root.SetCenterPoint(Vector3 { X: r.cx(), Y: r.cy(), Z: 0.0 })?;
        scale(&self.root, None, if down { 0.955 } else { 1.0 }, on, Duration::ZERO)
    }
    /// Rise towards the pointer by `dy` pixels; 0 to lie down again.
    pub fn lift(&self, dy: f32, on: Option<Spring>) -> Result<()> {
        if self.lifted.replace(dy) == dy {
            return Ok(());
        }
        go(&self.root, h!("Offset.Y"), None, dy, on, Duration::ZERO)
    }
    /// The point that stays while the glass grows, for expressions about it.
    pub(crate) fn rest(&self, v: &Visual) -> Result<()> {
        let x = self.gfx.compositor.CreateExpressionAnimationWithExpression(h!("Vector3(g.px, g.py, 0)"))?;
        x.SetReferenceParameter(h!("g"), &self.props)?;
        v.StartAnimation(h!("CenterPoint"), &x)
    }
    pub fn anchor(&self) -> (f32, f32) {
        self.anchor.get()
    }
    /// The two axes settle together after first expanding at different rates.
    /// Compositor-owned transforms never change the layout or mouse targets.
    pub fn unfold(&self, from: (f32, f32), time: Duration, side: bool) -> Result<()> {
        if time.is_zero() { return self.show(); }
        // Redirection inherits the compositor's current presentation value.
        // Calling show() here would snap both axes to 1 for a frame.
        let reverse = self.fade_until.take().is_some();
        self.visible.set(true);
        self.root.SetIsVisible(true)?;
        let time = if reverse { time.mul_f32(0.72) } else { time };
        self.shine(time, true);
        if !reverse {
            self.root.SetCenterPoint(Vector3 { X: from.0, Y: from.1, Z: 0. })?;
        }
        let c = &self.gfx.compositor;
        let rise = c.CreateCubicBezierEasingFunction(Vector2 { X: 0.20, Y: 0.60 }, Vector2 { X: 0.27, Y: 1. })?;
        let settle = c.CreateCubicBezierEasingFunction(Vector2 { X: 0.32, Y: 0. }, Vector2 { X: 0.55, Y: 1. })?;
        for (i, key) in SIDES.iter().enumerate() {
            let along = (i == 0) ^ side;
            let k = c.CreateScalarKeyFrameAnimation()?;
            if !reverse { k.InsertKeyFrame(0., if along { 0.60 } else { 0.38 })?; }
            let crest = if reverse { 1.002 } else if along { 1.006 } else { 1.010 };
            k.InsertKeyFrameWithEasingFunction(if along { 0.73 } else { 0.77 }, crest, &rise)?;
            k.InsertKeyFrameWithEasingFunction(1., 1., &settle)?;
            k.SetDuration(span(time))?;
            self.root.StartAnimation(key, &k)?;
        }
        fade(&self.root, (!reverse).then_some(0.04), 1., time.mul_f32(0.55), Duration::ZERO)
    }
    pub fn fold(&self, time: Duration, side: bool) -> Result<()> {
        if time.is_zero() || !self.visible() { return self.hide(); }
        self.visible.set(false);
        self.shine(time, false);
        self.fade_until.set(Some(Instant::now() + time));
        let c = &self.gfx.compositor;
        let away = c.CreateCubicBezierEasingFunction(Vector2 { X: 0.34, Y: 0.06 }, Vector2 { X: 0.61, Y: 0.97 })?;
        for (i, key) in SIDES.iter().enumerate() {
            let k = c.CreateScalarKeyFrameAnimation()?;
            k.InsertKeyFrameWithEasingFunction(1., if (i == 0) ^ side { 0.60 } else { 0.38 }, &away)?;
            k.SetDuration(span(time))?;
            self.root.StartAnimation(key, &k)?;
        }
        let opacity = c.CreateScalarKeyFrameAnimation()?;
        opacity.InsertKeyFrameWithEasingFunction(1., 0., &away)?;
        opacity.SetDuration(span(time))?;
        self.root.StartAnimation(h!("Opacity"), &opacity)
    }
    /// Fade and scale in from the point nearest its owner.
    pub fn pop_in(&self, from: (f32, f32), time: Duration) -> Result<()> {
        self.show()?;
        if time.is_zero() {
            return Ok(());
        }
        self.root.SetCenterPoint(Vector3 { X: from.0, Y: from.1, Z: 0.0 })?;
        fade(&self.root, Some(0.0), 1.0, time, Duration::ZERO)?;
        zoom(&self.root, Some(0.865), 1.0, time)
    }
    pub fn pop_out(&self, time: Duration) -> Result<()> {
        if time.is_zero() || !self.visible() {
            return self.hide();
        }
        self.visible.set(false);
        self.fade_until.set(Some(Instant::now() + time));
        fade(&self.root, None, 0.0, time, Duration::ZERO)?;
        zoom(&self.root, None, 0.88, time)
    }
    /// On its way out, but still to be seen.
    pub fn leaving(&self) -> bool {
        self.fade_until.get().is_some()
    }
    /// Finish a `pop_out`. Returns when to call again.
    pub fn tick(&self, now: Instant) -> Result<Option<Instant>> {
        match self.fade_until.get() {
            Some(t) if now >= t => self.hide().map(|_| None),
            other => Ok(other),
        }
    }
}

/// Run one number on a spring in the compositor, starting from where it is and how fast it moves.
pub fn drive(c: &Compositor, props: &CompositionPropertySet, name: &HSTRING, a: &mut Animated, target: f32, spring: Option<Spring>, now: Instant) -> Result<()> {
    let from = a.value(now);
    let v = a.go(now, target, spring);
    match spring {
        Some(s) if !a.settled(now) => {
            let x = c.CreateSpringScalarAnimation()?;
            x.SetDampingRatio(s.zeta)?;
            x.SetPeriod(span(s.period()))?;
            x.SetInitialValue(&single(from)?)?;
            x.SetInitialVelocity(v)?;
            x.SetFinalValue(&single(target)?)?;
            props.StartAnimation(name, &x)
        }
        _ => {
            props.InsertScalar(name, target)?;
            put(props, name, target)
        }
    }
}

pub fn fade(v: &impl Interface, from: Option<f32>, to: f32, time: Duration, delay: Duration) -> Result<()> {
    let v: Visual = v.cast()?;
    if time.is_zero() {
        v.SetOpacity(to)?;
        return put(&v, h!("Opacity"), to);
    }
    let c = v.Compositor()?;
    let a = c.CreateScalarKeyFrameAnimation()?;
    if let Some(f) = from {
        a.InsertKeyFrame(0.0, f)?;
    }
    a.InsertKeyFrameWithEasingFunction(1.0, to, &ease(&c)?)?;
    a.SetDuration(span(time))?;
    if !delay.is_zero() {
        a.SetDelayTime(span(delay))?;
        a.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
    }
    v.StartAnimation(h!("Opacity"), &a)
}

/// Both sides of a visual's size, each animated on its own: other movements touch only one of them.
const SIDES: [&HSTRING; 2] = [h!("Scale.X"), h!("Scale.Y")];

/// Gentle initial acceleration when folding a grid back into a card.
/// Omit the initial keyframe to inherit a still-running entrance animation.
pub fn recede(v: &ContainerVisual, to: f32, time: Duration) -> Result<()> {
    let c = v.Compositor()?;
    let a = c.CreateScalarKeyFrameAnimation()?;
    let ease = c.CreateCubicBezierEasingFunction(Vector2 { X: 0.29, Y: 0.06 }, Vector2 { X: 0.43, Y: 1. })?;
    a.InsertKeyFrameWithEasingFunction(1., to, &ease)?;
    a.SetDuration(span(time))?;
    SIDES.iter().try_for_each(|n| v.StartAnimation(n, &a))
}

pub fn zoom(v: &impl Interface, from: Option<f32>, to: f32, time: Duration) -> Result<()> {
    let v: Visual = v.cast()?;
    let c = v.Compositor()?;
    let a = c.CreateScalarKeyFrameAnimation()?;
    if let Some(f) = from {
        a.InsertKeyFrame(0.0, f)?;
    }
    a.InsertKeyFrameWithEasingFunction(1.0, to, &ease(&c)?)?;
    a.SetDuration(span(time.max(Duration::from_millis(1))))?;
    SIDES.iter().try_for_each(|n| v.StartAnimation(n, &a))
}

/// Set one number of something that may be moving, at once. An animation surely takes the place of
/// the one before. A value set after stopping that one can get lost, because the compositor skips
/// what it believes to be there already and does not know where the animation has got to.
pub fn put(o: &impl Interface, name: &HSTRING, v: f32) -> Result<()> {
    let o: CompositionObject = o.cast()?;
    let a = o.Compositor()?.CreateScalarKeyFrameAnimation()?;
    a.InsertKeyFrame(0.0, v)?;
    a.InsertKeyFrame(1.0, v)?;
    a.SetDuration(span(Duration::from_millis(1)))?;
    o.StartAnimation(name, &a)
}

/// Send one number of something to a value: on a spring that starts from where it is, as fast as it
/// moves, or from `from`; without a spring at once. It sets out `after` a while.
pub fn go(o: &impl Interface, name: &HSTRING, from: Option<f32>, to: f32, on: Option<Spring>, after: Duration) -> Result<()> {
    let o: CompositionObject = o.cast()?;
    let c = o.Compositor()?;
    // A spring without a way to go would not even start, and leave everything as it is.
    let Some(s) = on.filter(|_| from != Some(to)) else {
        return put(&o, name, to);
    };
    let a = c.CreateSpringScalarAnimation()?;
    a.SetDampingRatio(s.zeta)?;
    a.SetPeriod(span(s.period()))?;
    a.SetFinalValue(&single(to)?)?;
    if let Some(f) = from {
        a.SetInitialValue(&single(f)?)?;
    }
    if !after.is_zero() {
        a.SetDelayTime(span(after))?;
        a.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
    }
    o.StartAnimation(name, &a)
}
pub fn scale(v: &impl Interface, from: Option<f32>, to: f32, on: Option<Spring>, after: Duration) -> Result<()> {
    SIDES.iter().try_for_each(|n| go(v, n, from, to, on, after))
}

/// Quick start, long soft landing.
pub fn ease(c: &Compositor) -> Result<CubicBezierEasingFunction> {
    c.CreateCubicBezierEasingFunction(Vector2 { X: 0.16, Y: 1.0 }, Vector2 { X: 0.3, Y: 1.0 })
}

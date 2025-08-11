use pelican_ui::events::OnEvent;
use pelican_ui::drawable::{Drawable, Component, Align, Image};
use pelican_ui::layout::{Area, SizeRequest, Layout};
use pelican_ui::{Context, Component};

use pelican_ui_std::{
    TextStyle, Row, Padding, Size,
    Offset, Column, Stack,
    ExpandableText,
    Button, Bin,
};

use super::CTAButtons;

#[derive(Debug, Component)]
pub struct InfoSection(Row, Option<Bin<Stack, Image>>, SectionData, Option<Bin<Stack, Image>>);
impl OnEvent for InfoSection {}

impl InfoSection {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        ctx: &mut Context, 
        image: Image,
        title: &str,
        subtitle: &str, 
        description: &str,
        button: &str, 
        on_click: impl FnMut(&mut Context) + 'static,
        flip: bool
    ) -> Self {
        let width = Size::custom(move |widths: Vec<(f32, f32)>| (widths[0].0, f32::MAX) );
        let image = Bin(
            Stack(Offset::Center, Offset::Center, width, Size::fill(), Padding::default()),
            image
        );
        let (first, second) = match flip {
            true => (Some(image), None),
            false => (None, Some(image)),
        };
        InfoSection (
            Row::new(48.0, Offset::Center, Size::Fit, Padding::new(48.0)),
            first,
            SectionData::new(ctx, title, subtitle, description, button, on_click),
            second
        )
    }
}

#[derive(Debug, Component)]
struct SectionData(Column, InfoSectionTitle, ExpandableText, Button);
impl OnEvent for SectionData {}

impl SectionData {
    fn new(
        ctx: &mut Context, 
        title: &str, 
        subtitle: &str, 
        description: &str, 
        button: &str, 
        on_click: impl FnMut(&mut Context) + 'static
    ) -> Self {
        let text_size = ctx.theme.fonts.size.lg;
        SectionData(
            Column::new(24.0, Offset::Start, Size::Fit, Padding::default()), 
            InfoSectionTitle::new(ctx, title, subtitle),
            ExpandableText::new(ctx, description, TextStyle::Primary, text_size, Align::Left, None),
            CTAButtons::secondary(ctx, button, on_click)
        )
    }
}

#[derive(Debug, Component)]
struct InfoSectionTitle(Column, ExpandableText, ExpandableText);
impl OnEvent for InfoSectionTitle {}

impl InfoSectionTitle {
    fn new(ctx: &mut Context, title: &str, subtitle: &str) -> Self {
        let font_size = ctx.theme.fonts.size;
        InfoSectionTitle(
            Column::new(12.0, Offset::Start, Size::fill(), Padding::default()), 
            ExpandableText::new(ctx, title, TextStyle::Heading, font_size.h2, Align::Left, None),
            ExpandableText::new(ctx, subtitle, TextStyle::Heading, font_size.h4, Align::Left, None),
        )
    }
}

// #[derive(Debug, Component)]
// pub struct LandingPageCTA(Row, Button, Button);
// impl OnEvent for LandingPageCTA {}

// impl LandingPageCTA {
//     pub fn new(
//         ctx: &mut Context, 
//         cta1: (&str, impl FnMut(&mut Context) + 'static),
//         cta2: (&str, impl FnMut(&mut Context) + 'static)
//     ) -> Self {
//         LandingPageCTA(
//             Row::center(24.0), 
//             CTAButtons::secondary(ctx, cta1.0, cta1.1), 
//             CTAButtons::primary(ctx, cta2.0, cta2.1)
//         )
//     }
// }
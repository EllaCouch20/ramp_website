use pelican_ui::events::OnEvent;
use pelican_ui::drawable::{Drawable, Component};
use pelican_ui::layout::{Area, SizeRequest, Layout};
use pelican_ui::{Context, Component};

use pelican_ui_std::{
    Stack, Content, Page,
    Offset, Brand, AppPage,
    ExpandableImage
};

use crate::{TitleSection, InfoSection, SectionDivider};

#[derive(Debug, Component)]
pub struct MaverickHome(Stack, Page);
impl OnEvent for MaverickHome {}

impl AppPage for MaverickHome {
    fn has_nav(&self) -> bool { false }
    fn navigate(self: Box<Self>, _ctx: &mut Context, _index: usize) -> Result<Box<dyn AppPage>, Box<dyn AppPage>> { Ok(self) }
}


impl MaverickHome {
    pub fn new(ctx: &mut Context) -> Self {
        let white = ctx.theme.colors.shades.white;
        ctx.theme.colors.text.heading = white;
        ctx.theme.colors.button.secondary_default.outline = white;
        ctx.theme.colors.button.secondary_default.label = white;
        ctx.theme.colors.button.secondary_hover.outline = white;
        ctx.theme.colors.button.secondary_hover.label = white;

        let title = ctx.theme.brand.illustrations.get("maverick_title").unwrap();
        let maverick1 = ctx.theme.brand.illustrations.get("maverick1").unwrap();
        let maverick2 = ctx.theme.brand.illustrations.get("maverick2").unwrap();
        let maverick3 = ctx.theme.brand.illustrations.get("maverick3").unwrap();
        let maverick4 = ctx.theme.brand.illustrations.get("maverick4").unwrap();

        let maverick1 = Brand::new(maverick1, (280.0, 280.0));
        let maverick2 = Brand::new(maverick2, (462.0, 298.0));
        let maverick3 = Brand::new(maverick3, (272.0, 272.0));
        let maverick4 = Brand::new(maverick4, (462.0, 298.0));
        
        let title_img = ExpandableImage::new(title, (1110.0, 210.0));

        let title = TitleSection::new(ctx, title_img, None,
            ("Visit our GitHub.", |ctx: &mut Context| {println!("Navigate To GitHub.")}),
            ("Learn more now.", |ctx: &mut Context| {println!("Navigate To Playground.")})
        );
        let section1 = InfoSection::new(ctx, maverick1, 
            "Maverick OS", "One target-agnostic OS layer for every platform",
            "Maverick OS abstracts away platform quirks so a single codebase can hit desktop, mobile, web, and more without rewrites. You build on top of a stable, predictable layer, and Maverick handles the gritty portability details. Less time porting, more time shipping.", 
            "Checkout our GitHub.",
            |ctx: &mut Context| println!("Navigate."), false
        );
        let section2 = InfoSection::new(ctx, maverick2, 
            "Consistent.", "Mobile. Desktop. Web.",
            "With a unified runtime and capability surface, Maverick OS removes the “it works here, not there” problem. Inputs, graphics, files, and concurrency are normalized behind one coherent interface. Your app logic stays pure; Maverick does the adaptation.", 
            "Build at full speed.",
            |ctx: &mut Context| println!("Navigate."), true
        );
        let section3 = InfoSection::new(ctx, maverick3, 
            "Shipping Made Automatic.", "Predictable Runtime, Zero Surprises",
            "From bundling to code signing to delta updates, Maverick OS streamlines the entire release pipeline. Ship to every target with a single command. Rollouts, rollbacks, and staged releases are first‑class, not bolt‑ons.", 
            "Ship everywhere, now.",
            |ctx: &mut Context| println!("Navigate."), false
        );
        let section4 = InfoSection::new(ctx, maverick4, 
            "Unified Input. Native Power.", "From keystrokes to cameras.",
            "Maverick OS pipes all user inputs — touch, mouse, keyboard, gamepads — into a single, easy-to-interpret event system. No platform-specific headaches, just clean events you can rely on. Need native features like the photo roll, camera, or local storage? Maverick OS exposes them through a simple, cross-platform API so you can tap into device capabilities without writing platform-specific code.", 
            "Harness native features.",
            |ctx: &mut Context| println!("Navigate."), true
        );
        
        let content = Content::new(Offset::Start, vec![
            Box::new(title), 
            Box::new(SectionDivider::new(ctx)), 
            Box::new(section1), 
            Box::new(SectionDivider::new(ctx)), 
            Box::new(section2),
            Box::new(SectionDivider::new(ctx)), 
            Box::new(section3),
            Box::new(SectionDivider::new(ctx)), 
            Box::new(section4),
        ]);
        MaverickHome(Stack::default(), Page::new(None, content, None))
    }
}
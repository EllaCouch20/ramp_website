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
pub struct PelicanHome(Stack, Page);
impl OnEvent for PelicanHome {}

impl AppPage for PelicanHome {
    fn has_nav(&self) -> bool { false }
    fn navigate(self: Box<Self>, _ctx: &mut Context, _index: usize) -> Result<Box<dyn AppPage>, Box<dyn AppPage>> { Ok(self) }
}


impl PelicanHome {
    pub fn new(ctx: &mut Context) -> Self {
        ctx.theme.colors.text.heading = ctx.theme.colors.shades.white;
        let pelican = ctx.theme.colors.illustration.colors.get("pelican").unwrap();
        ctx.theme.colors.button.secondary_default.outline = *pelican;
        ctx.theme.colors.button.secondary_default.label = *pelican;
        ctx.theme.colors.button.secondary_hover.outline = *pelican;
        ctx.theme.colors.button.secondary_hover.label = *pelican;

        let title = ctx.theme.brand.illustrations.get("pelican_title").unwrap();
        let pelican1 = ctx.theme.brand.illustrations.get("pelican1").unwrap();
        let pelican2 = ctx.theme.brand.illustrations.get("pelican2").unwrap();
        let pelican3 = ctx.theme.brand.illustrations.get("pelican3").unwrap();
        let pelican4 = ctx.theme.brand.illustrations.get("pelican4").unwrap();

        let pelican1 = Brand::new(pelican1, (360.0, 320.0));
        let pelican2 = Brand::new(pelican2, (390.0, 317.0));
        let pelican3 = Brand::new(pelican3, (430.0, 348.0));
        let pelican4 = Brand::new(pelican4, (450.0, 327.0));
        
        let title_img = ExpandableImage::new(title, (1200.0, 165.0));

        let title = TitleSection::new(ctx, title_img, 
            Some("The Future of Native UI."), 
            ("Visit our GitHub.", |ctx: &mut Context| {println!("Navigate To GitHub.")}),
            ("Learn more now.", |ctx: &mut Context| {println!("Navigate To Playground.")})
        );
        let section1 = InfoSection::new(ctx, pelican1, 
            "Pelican UI", "The Future of Native UI.",
            "Pelican UI is a Rust-native frontend framework at the heart of the RAMP Stack. It compiles effortlessly to web, desktop, and native targets. Pelican harnesses the raw power of GPU acceleration via wgpu to deliver slick, high-performance rendering.", 
            "Create seamless UI.",
            |ctx: &mut Context| println!("Navigate."), false
        );
        let section2 = InfoSection::new(ctx, pelican2, 
            "One Codebase. All Targets.", "Write once. Ship to any platform.",
            "Pelican UI runs on Maverick OS and compiles to Web, Android, iOS, Linux and Windows. Allowing developers to build beautiful, high-performance apps with a single codebase. No need to rewrite or port for every device.", 
            "Customize without limits.",
            |ctx: &mut Context| println!("Navigate."), true
        );
        let section3 = InfoSection::new(ctx, pelican3, 
            "Consistent By Default.", "Keep your design system tight and tidy.",
            "Say goodbye to scattered styles and one off tweaks. Pelican UI uses a unified theme object to drive every design decision. From colors to typography, designers stay happy, and devs stay fast. It’s consistent, predictable, and extremely simple to customize.", 
            "Ship polished apps.",
            |ctx: &mut Context| println!("Navigate."), false
        );
        let section4 = InfoSection::new(ctx, pelican4, 
            "Rust In Every Pixel.", "No drag-and-drop. Just Rust.",
            "Pelican UI skips the hand-holding and gets straight to business. There’s no bulky framework, no magic abstractions. Just clean, composable components built in Rust. You get full control, native performance, and a streamlined developer experience that moves fast and stays out of your way.", 
            "Craft pixel perfect designs.",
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
        PelicanHome(Stack::default(), Page::new(None, content, None))
    }
}
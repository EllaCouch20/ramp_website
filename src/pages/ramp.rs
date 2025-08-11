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
pub struct RampHome(Stack, Page);
impl OnEvent for RampHome {}

impl AppPage for RampHome {
    fn has_nav(&self) -> bool { false }
    fn navigate(self: Box<Self>, _ctx: &mut Context, _index: usize) -> Result<Box<dyn AppPage>, Box<dyn AppPage>> { Ok(self) }
}

impl RampHome {
    pub fn new(ctx: &mut Context) -> Self {
        let white = ctx.theme.colors.shades.white;
        ctx.theme.colors.text.heading = white;
        ctx.theme.colors.button.secondary_default.outline = white;
        ctx.theme.colors.button.secondary_default.label = white;
        ctx.theme.colors.button.secondary_hover.outline = white;
        ctx.theme.colors.button.secondary_hover.label = white;
        let title_img = ctx.theme.brand.illustrations.get("ramp_title").unwrap();
        let rust_logo = ctx.theme.brand.illustrations.get("rust_logo").unwrap();
        let air_full = ctx.theme.brand.illustrations.get("air_full").unwrap();
        let pelican_logo = ctx.theme.brand.illustrations.get("pelican_logo").unwrap();
        let maverick = ctx.theme.brand.illustrations.get("maverick").unwrap();
        let ramp_logo = ctx.theme.brand.wordmark.clone();

        let ramp_logo = Brand::new(ramp_logo, (412.0, 168.0));
        let rust_logo = Brand::new(rust_logo, (204.0, 204.0));
        let air_full = Brand::new(air_full, (190.0, 216.0));
        let pelican_logo = Brand::new(pelican_logo, (196.0, 186.0));
        let maverick = Brand::new(maverick, (398.0, 105.0));
        
        let font_size = ctx.theme.fonts.size;
        let title_img = ExpandableImage::new(title_img, (1056.0, 90.0));
        let title = TitleSection::new(ctx, title_img, 
            Some("RUST • AIR • MAVERICK OS • PELICAN UI"), 
            ("Visit our GitHub.", |ctx: &mut Context| {println!("Navigate To GitHub.")}),
            ("Try our playground.", |ctx: &mut Context| {println!("Navigate To Playground.")})
        );
        let section1 = InfoSection::new(ctx, ramp_logo, 
            "The RAMP Stack.", "The Ultimate Developer Stack",
            "RAMP is a powerful, integrated developer stack designed from the ground up to deliver speed, flexibility, and cross-platform reach. Built around Rust’s performance and safety, it combines a decentralized server system, a versatile OS layer, and a cutting-edge UI framework. Everything you need to build, deploy, and scale modern apps effortlessly.", 
            "Check out our GitHub.",
            |ctx: &mut Context| println!("Navigate."), false
        );
        let section2 = InfoSection::new(ctx, rust_logo, 
            "Rust.", "The Backbone of RAMP",
            "Rust is the backbone of the RAMP stack. Hundreds of companies around the world are using Rust in production today for fast, low-resource, cross-platform solutions. From startups to large corporations, from embedded devices to scalable web services, Rust is a great fit.", 
            "Try our Rust course.",
            |ctx: &mut Context| println!("Navigate."), true
        );
        let section3 = InfoSection::new(ctx, air_full, 
            "AIR", "Anonymous. Isolated. Redundant.",
            "AIR is the decentralized server framework designed for secure applications. Built from the ground up on Rust, it ensures your backend is resilient, secure, and ready to handle the demands of distributed systems. ", 
            "Power your project.",
            |ctx: &mut Context| println!("Navigate."), false
        );
        let section4 = InfoSection::new(ctx, maverick, 
            "Maverick OS", "Every. Single. Target.",
            "Maverick OS is the custom operating system layer that makes deploying RAMP-built apps effortless across all platforms. Whether desktop, mobile, or web, Maverick OS ensures your software runs smoothly everywhere. One build, endless targets.", 
            "Deploy anywhere now.",
            |ctx: &mut Context| println!("Navigate."), true
        );
        let section5 = InfoSection::new(ctx, pelican_logo, 
            "Pelican UI", "WGPU-Based Interface Framework.",
            "Pelican UI is the powerful UI framework at the heart of RAMP’s frontend experience. Built on wgpu and Rust, it offers a unified theming system, lightning-fast rendering, and developer-friendly customization, helping you create stunning, consistent interfaces with ease.", 
            "Build better interfaces.",
            |ctx: &mut Context| println!("Navigate."), false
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
            Box::new(SectionDivider::new(ctx)), 
            Box::new(section5),
        ]);
        RampHome(Stack::default(), Page::new(None, content, None))
    }
}

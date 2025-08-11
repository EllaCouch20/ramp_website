use pelican_ui::{ColorResources, Theme, Context, Plugins, Plugin, include_assets, maverick_start, start, Application, PelicanEngine, MaverickOS};
use pelican_ui::drawable::{Drawable, Color};
use pelican_ui::theme::{IllustrationColors, ButtonColorScheme, ButtonColors, BrandColor, TextColor, OutlineColor, BackgroundColor, ShadesColor, StatusColor};
use pelican_ui_std::{Interface, AppPage};
use pelican_ui::runtime::{Services, ServiceList};
use std::collections::BTreeMap;
use std::collections::HashMap;

mod pages;
use pages::*;
mod components;
use components::*;

pub struct MyApp;
impl Services for MyApp {
    fn services() -> ServiceList {ServiceList(BTreeMap::new())}
}

impl Plugins for MyApp {
    fn plugins(_ctx: &mut Context) -> Vec<Box<dyn Plugin>> {vec![]}
}

impl Application for MyApp {
    async fn new(ctx: &mut Context) -> Box<dyn Drawable> {
        ctx.assets.include_assets(include_assets!("./resources"));
        ctx.theme = Self::theme(ctx);

        let home = RampHome::new(ctx);

        let navigation = vec![
            ("wallet", "RAMP".to_string(), None, Some(Box::new(|ctx: &mut Context| Box::new(RampHome::new(ctx)) as Box<dyn AppPage>) as Box<dyn FnMut(&mut Context) -> Box<dyn AppPage>>)),
            ("wallet", "AIR".to_string(), None, Some(Box::new(|ctx: &mut Context| Box::new(AIRHome::new(ctx)) as Box<dyn AppPage>) as Box<dyn FnMut(&mut Context) -> Box<dyn AppPage>>)),
            ("wallet", "Maverick OS".to_string(), None, Some(Box::new(|ctx: &mut Context| Box::new(MaverickHome::new(ctx)) as Box<dyn AppPage>) as Box<dyn FnMut(&mut Context) -> Box<dyn AppPage>>)),
            ("wallet", "Pelican UI".to_string(), None, Some(Box::new(|ctx: &mut Context| Box::new(PelicanHome::new(ctx)) as Box<dyn AppPage>) as Box<dyn FnMut(&mut Context) -> Box<dyn AppPage>>)),
            ("wallet", "Docs".to_string(), None, Some(Box::new(|ctx: &mut Context| Box::new(Documentation::new(ctx)) as Box<dyn AppPage>) as Box<dyn FnMut(&mut Context) -> Box<dyn AppPage>>)),
        ];

        let socials = Some(vec![
            ("discord", "discord.com".to_string()),
            ("instagram", "instagram.com".to_string()),
            ("x", "x.com".to_string()),
            // ("facebook", "facebook.com".to_string()),
        ]);

        let interface = Interface::new(ctx, Box::new(home), Some((0_usize, navigation, vec![])), socials);
        Box::new(interface)
    }
}

impl MyApp {
    pub fn theme(ctx: &mut Context) -> Theme {
        let mut theme = Theme::default(&mut ctx.assets);

        theme.brand.set_wordmark(ctx, "brand/ramp_wordmark.svg");
        theme.brand.illustrations.insert(ctx, "ramp_title", "brand/ramp_title.svg");
        theme.brand.illustrations.insert(ctx, "air_title", "brand/air_title.svg");
        theme.brand.illustrations.insert(ctx, "rust_logo", "brand/rust.svg");
        theme.brand.illustrations.insert(ctx, "air_full", "brand/air_full.svg");
        theme.brand.illustrations.insert(ctx, "pelican_logo", "brand/pelican_logo.svg");
        theme.brand.illustrations.insert(ctx, "maverick", "brand/maverick_logo.svg");
        theme.brand.illustrations.insert(ctx, "air1", "brand/air1.svg");
        theme.brand.illustrations.insert(ctx, "air2", "brand/air2.svg");
        theme.brand.illustrations.insert(ctx, "air3", "brand/air3.svg");
        theme.brand.illustrations.insert(ctx, "air_logo", "brand/air_logo.svg");
        theme.brand.illustrations.insert(ctx, "pelican1", "brand/pelican1.png");
        theme.brand.illustrations.insert(ctx, "pelican2", "brand/pelican2.png");
        theme.brand.illustrations.insert(ctx, "pelican3", "brand/pelican3.png");
        theme.brand.illustrations.insert(ctx, "pelican4", "brand/pelican4.png");
        theme.brand.illustrations.insert(ctx, "pelican_title", "brand/pelican_title.svg");
        theme.brand.illustrations.insert(ctx, "maverick1", "brand/maverick1.svg");
        theme.brand.illustrations.insert(ctx, "maverick2", "brand/maverick2.svg");
        theme.brand.illustrations.insert(ctx, "maverick3", "brand/maverick3.svg");
        theme.brand.illustrations.insert(ctx, "maverick4", "brand/maverick4.svg");
        theme.brand.illustrations.insert(ctx, "maverick_title", "brand/maverick_title.svg");

        theme.colors = ColorResources::new(
            BackgroundColor::default(),
            OutlineColor::default(),
            StatusColor::default(),
            TextColor {
                primary: Color::from_hex("FFFFFF", 255),
                secondary: Color::from_hex("B7B3B1", 255),
                heading: Color::from_hex("FFFFFF", 255),
            },
            BrandColor::default(),
            ShadesColor::default(),
            ButtonColors {
                primary_default: ButtonColorScheme {
                    background: Color::from_hex("FFFFFF", 255),
                    label: Color::from_hex("000000", 255),
                    outline: Color::from_hex("FFFFFF", 0),
                },
                primary_disabled: ButtonColorScheme {
                    background: Color::from_hex("837A7A", 255),
                    label: Color::from_hex("000000", 255),
                    outline: Color::from_hex("FFFFFF", 0),
                },
                primary_hover: ButtonColorScheme {
                    background: Color::from_hex("DDDDDD", 255),
                    label: Color::from_hex("000000", 255),
                    outline: Color::from_hex("FFFFFF", 0),
                },
                primary_selected: ButtonColorScheme {
                    background: Color::from_hex("DDDDDD", 255),
                    label: Color::from_hex("000000", 255),
                    outline: Color::from_hex("FFFFFF", 0),
                },
                primary_pressed: ButtonColorScheme {
                    background: Color::from_hex("DDDDDD", 255),
                    label: Color::from_hex("000000", 255),
                    outline: Color::from_hex("FFFFFF", 0),
                },

                secondary_default: ButtonColorScheme {
                    background: Color::from_hex("000000", 0),
                    label: Color::from_hex("FFFFFF", 255),
                    outline: Color::from_hex("FFFFFF", 255),
                },
                secondary_disabled: ButtonColorScheme {
                    background: Color::from_hex("78716c", 255),
                    label: Color::from_hex("000000", 255),
                    outline:Color::from_hex("000000", 255),
                },
                secondary_hover: ButtonColorScheme {
                    background: Color::from_hex("252525", 255),
                    label: Color::from_hex("FFFFFF", 255),
                    outline: Color::from_hex("A49C9A", 255),
                },
                secondary_selected: ButtonColorScheme {
                    background: Color::from_hex("252525", 255),
                    label: Color::from_hex("FFFFFF", 255),
                    outline: Color::from_hex("A49C9A", 255),
                },
                secondary_pressed: ButtonColorScheme {
                    background: Color::from_hex("252525", 255),
                    label: Color::from_hex("FFFFFF", 255),
                    outline: Color::from_hex("A49C9A", 255),
                },

                ghost_default: ButtonColorScheme {
                    background: Color::from_hex("000000", 0),
                    label: Color::from_hex("FFFFFF", 255),
                    outline: Color::from_hex("000000", 0),
                },
                ghost_disabled: ButtonColorScheme {
                    background: Color::from_hex("000000", 0),
                    label: Color::from_hex("78716c", 255),
                    outline: Color::from_hex("000000", 0),
                },
                ghost_hover: ButtonColorScheme {
                    background: Color::from_hex("262322", 255),
                    label: Color::from_hex("FFFFFF", 255),
                    outline: Color::from_hex("FFFFFF", 255),
                },
                ghost_selected: ButtonColorScheme {
                    background: Color::from_hex("252525", 255),
                    label: Color::from_hex("FFFFFF", 255),
                    outline: Color::from_hex("FFFFFF", 0),
                },
                ghost_pressed: ButtonColorScheme {
                    background: Color::from_hex("252525", 255),
                    label: Color::from_hex("FFFFFF", 255),
                    outline: Color::from_hex("FFFFFF", 0),
                },
            },
            IllustrationColors {
                colors: HashMap::from([
                    ("air", Color::from_hex("FF0202", 255)),
                    ("pelican", Color::from_hex("6AFFD0", 255))
                ]),
            }
        );


       theme
    }
}

start!(MyApp);

// git clone https://github.com/emscripten-core/emsdk.git
// cd emsdk
// ./emsdk install latest
// ./emsdk activate latest
// source ./emsdk_env.sh

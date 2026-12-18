use std::borrow::Cow;

use gpui_kit::{AssetSource, SharedString};

#[cfg(target_family = "wasm")]
gpui_kit::assets::icon_assets!(
    KitIcons,
    [
        Search,
        Check,
        Close,
        Eye,
        EyeOff,
        Plus,
        Minus,
        ChevronDown,
        ChevronLeft,
        ChevronRight,
        Asterisk,
        CaseSensitive,
        Copy,
        File,
        Replace,
        WholeWord
    ]
);

#[cfg(target_family = "wasm")]
mod embedded {
    include!(concat!(env!("OUT_DIR"), "/embedded_assets.rs"));
}

#[derive(Clone, Copy, Debug, Default)]
pub struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        #[cfg(target_family = "wasm")]
        {
            if let Some(bytes) = embedded::get(path) {
                return Ok(Some(Cow::Borrowed(bytes)));
            }
            return KitIcons.load(path);
        }
        #[cfg(not(target_family = "wasm"))]
        {
            let _ = path;
            Ok(None)
        }
    }

    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        #[cfg(target_family = "wasm")]
        {
            let mut out: Vec<SharedString> = embedded::list(path)
                .into_iter()
                .map(SharedString::from)
                .collect();
            out.extend(KitIcons.list(path)?);
            return Ok(out);
        }
        #[cfg(not(target_family = "wasm"))]
        {
            let _ = path;
            Ok(Vec::new())
        }
    }
}

#![doc = include_str!("../README.md")]

// With the `leafy` feature, leafy under yew's name.
#[cfg(feature = "leafy")]
extern crate leafy as yew;
#[cfg(not(any(feature = "yew", feature = "leafy", feature = "_generator")))]
compile_error!("enable the `yew` (default) or `leafy` feature");

#[cfg(not(feature = "_generator"))]
mod generated;

#[cfg(not(feature = "_generator"))]
use yew::prelude::*;

#[cfg(not(feature = "_generator"))]
use yew::virtual_dom::AttrValue;

#[cfg(not(feature = "_generator"))]
pub(crate) struct IconCollection {
    name: &'static str,
    license: &'static str,
}

/// SVG icon design. Enable icon collections, consisting of
/// associated constants, with feature flags.
///
/// This is a pointer to a `static`, so each icon's data is included in the
/// binary at most once, no matter how many crates use it.
#[derive(Copy, Clone)]
#[cfg(not(feature = "_generator"))]
pub struct IconData(&'static IconDataInner);

#[cfg(not(feature = "_generator"))]
pub(crate) struct IconDataInner {
    collection: &'static IconCollection,
    /// Only included with the `debug_names` feature, to save space.
    #[cfg(feature = "debug_names")]
    name: &'static str,
    view_box: &'static str,
    paint: Paint,
    src: &'static str,
}

/// The `fill` and `stroke` attributes of the `<svg>`. Every icon uses one of
/// these combinations, so this saves storing five strings per icon.
#[cfg(not(feature = "_generator"))]
#[derive(Copy, Clone)]
#[allow(dead_code)] // Depends on which collections are enabled.
pub(crate) enum Paint {
    /// `fill="currentColor"`
    Fill,
    /// `fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"`
    Stroke2Round,
    /// `fill="none" stroke="currentColor" stroke-width="1.5"`
    Stroke1_5,
    /// None; the icon's elements specify their own.
    None,
}

#[cfg(not(feature = "_generator"))]
impl Paint {
    /// `fill`, `stroke`, `stroke-width`, `stroke-linecap`, and `stroke-linejoin`.
    fn attributes(self) -> [Option<&'static str>; 5] {
        match self {
            Self::Fill => [Some("currentColor"), None, None, None, None],
            Self::Stroke2Round => [
                Some("none"),
                Some("currentColor"),
                Some("2"),
                Some("round"),
                Some("round"),
            ],
            Self::Stroke1_5 => [Some("none"), Some("currentColor"), Some("1.5"), None, None],
            Self::None => [None; 5],
        }
    }
}

#[cfg(not(feature = "_generator"))]
impl PartialEq for IconData {
    fn eq(&self, other: &Self) -> bool {
        // Each icon is a distinct `static`.
        std::ptr::eq(self.0, other.0)
    }
}
#[cfg(not(feature = "_generator"))]
impl Eq for IconData {}
#[cfg(not(feature = "_generator"))]
impl Ord for IconData {
    /// By collection, then by name with the `debug_names` feature, otherwise
    /// by SVG contents.
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        #[cfg(feature = "debug_names")]
        let (a, b) = (self.0.name, other.0.name);
        #[cfg(not(feature = "debug_names"))]
        let (a, b) = (self.0.src, other.0.src);
        self.0
            .collection
            .name
            .cmp(other.0.collection.name)
            .then_with(|| a.cmp(b))
            .then_with(|| (self.0 as *const IconDataInner).cmp(&(other.0 as *const _)))
    }
}
#[cfg(not(feature = "_generator"))]
impl PartialOrd for IconData {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
#[cfg(not(feature = "_generator"))]
impl std::fmt::Debug for IconData {
    /// e.g. `LUCIDE_ARROW_LEFT_CIRCLE` with the `debug_names` feature,
    /// otherwise the collection and an address.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use std::fmt::Write;
        f.write_str(self.0.collection.name)?;
        f.write_char('_')?;
        #[cfg(feature = "debug_names")]
        return f.write_str(self.0.name);
        #[cfg(not(feature = "debug_names"))]
        return write!(f, "{:p}", self.0);
    }
}

/// For customizing icon rendering. Only `data` is required.
#[cfg(not(feature = "_generator"))]
#[derive(Properties, PartialEq)]
pub struct IconProps {
    /// Which icon to render. Enable icon collections with feature flags.
    pub data: IconData,
    /// Tooltip text.
    #[prop_or(None)]
    pub title: Option<AttrValue>,
    /// CSS width.
    #[prop_or("24".into())]
    pub width: AttrValue,
    /// CSS height.
    #[prop_or("24".into())]
    pub height: AttrValue,
    /// Callback when icon is clicked.
    #[prop_or(None)]
    pub onclick: Option<Callback<MouseEvent>>,
    /// Callback when icon is subject to context menu (usually means it was right-clicked).
    #[prop_or(None)]
    pub oncontextmenu: Option<Callback<MouseEvent>>,
    /// For CSS.
    #[prop_or_default]
    pub class: Classes,
    /// For inline CSS.
    #[prop_or(None)]
    pub style: Option<AttrValue>,
    /// For accessibility.
    #[prop_or(None)]
    pub role: Option<AttrValue>,
}

/// Renders a SVG icon. See [IconProps] for more information.
///
/// # Example
///
/// ```rust
/// use yew::prelude::*;
/// use yew_icons::{Icon, IconData};
///
/// let _ = html!{
///     <>
///         <Icon data={IconData::LUCIDE_ARROW_LEFT_CIRCLE}/>
///         <Icon data={IconData::LUCIDE_ARROW_UP_CIRCLE} width={"2em".to_owned()} height={"2em".to_owned()}/>
///         <Icon data={IconData::LUCIDE_ARROW_RIGHT_CIRCLE} onclick={Callback::from(|_: MouseEvent| {})}/>
///     </>
/// };
/// ```
#[cfg(not(feature = "_generator"))]
#[function_component(Icon)]
pub fn icon(IconProps {
    data,
    title,
    width,
    height,
    onclick,
    oncontextmenu,
    class,
    style,
    role,
}: &IconProps) -> Html {
    let data = data.0;
    let [fill, stroke, stroke_width, stroke_linecap, stroke_linejoin] = data.paint.attributes();
    yew::html!{
        <svg
            xmlns="http://www.w3.org/2000/svg"
            data-license={AttrValue::Static(data.collection.license)}
            viewBox={AttrValue::Static(data.view_box)}
            fill={fill.map(AttrValue::Static)}
            stroke={stroke.map(AttrValue::Static)}
            stroke-width={stroke_width.map(AttrValue::Static)}
            stroke-linecap={stroke_linecap.map(AttrValue::Static)}
            stroke-linejoin={stroke_linejoin.map(AttrValue::Static)}
            width={width.clone()}
            height={height.clone()}
            onclick={onclick.clone()}
            oncontextmenu={oncontextmenu.clone()}
            class={class.clone()}
            style={style.clone()}
            role={role.clone()}
            aria-hidden={if role.is_none() { Some("true") } else { None }}
        >
            if let Some(title) = title.clone() {
                <title>{title}</title>
            }
            {Html::from_html_unchecked(AttrValue::Static(data.src))}
        </svg>
    }
}

#[cfg(test)]
mod test {
    use crate::{Icon, IconData, IconProps};
    use yew::prelude::*;

    #[tokio::test]
    async fn test() {
        let data = IconData::LUCIDE_BEAKER;
        let props = move || IconProps {
            data,
            width: "2em".into(),
            height: "3em".into(),
            onclick: Some(Callback::from(|_e: MouseEvent| {})),
            class: Classes::new(),
            oncontextmenu: None,
            style: None,
            title: None,
            role: Some("presentation".into()),
        };

        // (Leafy's server renderer is synchronous, and takes the props.)
        #[cfg(not(feature = "leafy"))]
        let rendered = yew::ServerRenderer::<Icon>::with_props(props)
            .render()
            .await;
        #[cfg(feature = "leafy")]
        let rendered = yew::ServerRenderer::<Icon>::with_props(props()).render();

        assert!(rendered.contains("2em"), "{data:?} {}", rendered);
        assert!(rendered.contains("3em"), "{data:?} {}", rendered);
        assert!(rendered.contains(r#"viewBox="0 0 24 24""#), "{}", rendered);
        assert!(rendered.contains(r#"stroke-linecap="round""#), "{}", rendered);

        #[cfg(feature = "debug_names")]
        assert_eq!(format!("{data:?}"), "LUCIDE_BEAKER");
        assert_eq!(data, IconData::LUCIDE_BEAKER);
        assert_ne!(data, IconData::LUCIDE_BELL);

    }
}

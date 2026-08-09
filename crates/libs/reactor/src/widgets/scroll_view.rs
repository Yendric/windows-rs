use super::*;
use std::rc::Rc;

/// Typed access to a mounted native `ScrollView`.
#[derive(Clone)]
pub struct ScrollViewHandle(windows_core::IInspectable);

impl sealed::ElementHandle for ScrollViewHandle {
    fn from_native(native: windows_core::IInspectable) -> Self {
        Self(native)
    }
}

impl ScrollViewHandle {
    /// Scrolls to an absolute offset, animated by WinUI by default.
    /// Returns the correlation id of the scroll operation.
    pub fn scroll_to(&self, horizontal_offset: f64, vertical_offset: f64) -> Result<i32> {
        let scroll_view: bindings::IScrollView = self.0.cast()?;
        scroll_view.ScrollTo(horizontal_offset, vertical_offset)
    }

    /// Scrolls to a vertical offset, leaving the horizontal offset at zero.
    pub fn scroll_to_vertical_offset(&self, vertical_offset: f64) -> Result<i32> {
        self.scroll_to(0.0, vertical_offset)
    }
}

/// Content orientation for [`ScrollView`].
/// Maps to `ScrollingContentOrientation` in WinUI.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum ScrollViewContentOrientation {
    /// Content scrolls vertically.
    #[default]
    Vertical,
    /// Content scrolls horizontally.
    Horizontal,
    /// No scrolling.
    None,
    /// Content scrolls in both directions.
    Both,
}

/// `Microsoft.UI.Xaml.Controls.ScrollView`. A modern scroll container
/// (replaces the legacy `ScrollViewer`).
#[derive(Clone, Debug, PartialEq)]
pub struct ScrollView {
    pub key: Option<String>,
    pub modifiers: Modifiers,
    pub child: Box<Element>,
    pub horizontal_scroll_bar_visibility: ScrollingScrollBarVisibility,
    pub vertical_scroll_bar_visibility: ScrollingScrollBarVisibility,
    pub content_orientation: ScrollViewContentOrientation,
    pub mounted: Option<Callback<Option<windows_core::IInspectable>>>,
}

impl ElementRefExt for ScrollView {
    type Handle = ScrollViewHandle;
}

impl Default for ScrollView {
    fn default() -> Self {
        Self {
            key: None,
            modifiers: Modifiers::default(),
            child: Box::new(Element::Empty),
            horizontal_scroll_bar_visibility: ScrollingScrollBarVisibility::Auto,
            vertical_scroll_bar_visibility: ScrollingScrollBarVisibility::Auto,
            content_orientation: ScrollViewContentOrientation::Vertical,
            mounted: None,
        }
    }
}

impl ScrollView {
    pub fn new(child: impl Into<Element>) -> Self {
        Self {
            child: Box::new(child.into()),
            ..Default::default()
        }
    }

    pub fn horizontal_scroll_bar_visibility(mut self, v: ScrollingScrollBarVisibility) -> Self {
        self.horizontal_scroll_bar_visibility = v;
        self
    }

    pub fn vertical_scroll_bar_visibility(mut self, v: ScrollingScrollBarVisibility) -> Self {
        self.vertical_scroll_bar_visibility = v;
        self
    }

    pub fn content_orientation(mut self, v: ScrollViewContentOrientation) -> Self {
        self.content_orientation = v;
        self
    }

    /// Callback invoked once after the native `ScrollView` is created.
    pub fn on_mounted(mut self, f: impl Fn(ScrollViewHandle) + 'static) -> Self {
        self.mounted = Some(Callback::new(move |native: Option<_>| {
            if let Some(native) = native {
                f(ScrollViewHandle(native));
            }
        }));
        self
    }

    /// Callback invoked when the `ScrollView`'s layout size changes.
    pub fn on_resize(mut self, f: impl Fn(f64, f64) + 'static) -> Self {
        let f = Rc::new(f);
        let prev = self.mounted.take();
        self.mounted = Some(Callback::new(
            move |native: Option<windows_core::IInspectable>| {
                if let Some(ref cb) = prev {
                    cb.invoke(native.clone());
                }
                let Some(native) = native else {
                    return;
                };
                if let Ok(fe) = native.cast::<bindings::IFrameworkElement>() {
                    let f = f.clone();
                    if let Ok(revoker) = fe.SizeChanged(move |_sender, args| {
                        if let Some(args) = args.as_ref()
                            && let Ok(s) = args.NewSize()
                        {
                            f(s.width as f64, s.height as f64);
                        }
                    }) {
                        // `into_token` avoids pinning the element alive forever.
                        let _ = revoker.into_token();
                    }
                }
            },
        ));
        self
    }
}

impl Widget for ScrollView {
    widget_header!(ControlKind::ScrollView);
    fn bindings(&self) -> PropBindings {
        generated::scroll_view_bindings(self)
    }
    fn children(&self) -> Children<'_> {
        Children::PositionalSingle(&self.child)
    }
    fn on_mounted_callback(&self) -> Option<&Callback<Option<windows_core::IInspectable>>> {
        self.mounted.as_ref()
    }
}

pub fn scroll_view(child: impl Into<Element>) -> ScrollView {
    ScrollView::new(child)
}

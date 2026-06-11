use super::*;
use std::cell::RefCell;
use std::rc::Rc;
use windows_core::Interface;

/// Opaque handle to the native `ScrollView`, passed to
/// [`on_ready`](ScrollViewWidget::on_ready).
#[derive(Clone)]
pub struct ScrollViewHandle(windows_core::IInspectable);

impl ScrollViewHandle {
    /// Scroll to a vertical offset. WinUI animates `ScrollView::ScrollTo` by
    /// default, matching native WinUI behavior.
    pub fn scroll_to_vertical_offset(&self, vertical_offset: f64) -> windows_core::Result<i32> {
        self.scroll_to(0.0, vertical_offset)
    }

    /// Scroll to an absolute offset. Returns WinUI's correlation id for the
    /// scroll operation.
    pub fn scroll_to(
        &self,
        horizontal_offset: f64,
        vertical_offset: f64,
    ) -> windows_core::Result<i32> {
        let scroll_view: crate::bindings::ScrollView = self.0.cast()?;
        scroll_view.ScrollTo(horizontal_offset, vertical_offset)
    }
}

/// Scroll bar visibility for [`ScrollViewWidget`].
/// Maps to `ScrollingScrollBarVisibility` in WinUI.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum ScrollViewScrollBarVisibility {
    /// Shown only when needed.
    #[default]
    Auto,
    /// Always visible.
    Visible,
    /// Hidden but scrolling is still enabled.
    Hidden,
}

/// Content orientation for [`ScrollViewWidget`].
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
pub struct ScrollViewWidget {
    pub key: Option<String>,
    pub modifiers: Modifiers,
    pub child: Box<Element>,
    pub horizontal_scroll_bar_visibility: ScrollViewScrollBarVisibility,
    pub vertical_scroll_bar_visibility: ScrollViewScrollBarVisibility,
    pub content_orientation: ScrollViewContentOrientation,
    pub(crate) mounted: Option<Callback<windows_core::IInspectable>>,
}

impl Default for ScrollViewWidget {
    fn default() -> Self {
        Self {
            key: None,
            modifiers: Modifiers::default(),
            child: Box::new(Element::Empty),
            horizontal_scroll_bar_visibility: ScrollViewScrollBarVisibility::Auto,
            vertical_scroll_bar_visibility: ScrollViewScrollBarVisibility::Auto,
            content_orientation: ScrollViewContentOrientation::Vertical,
            mounted: None,
        }
    }
}

impl ScrollViewWidget {
    pub fn new(child: impl Into<Element>) -> Self {
        Self {
            child: Box::new(child.into()),
            ..Default::default()
        }
    }

    pub fn horizontal_scroll_bar_visibility(mut self, v: ScrollViewScrollBarVisibility) -> Self {
        self.horizontal_scroll_bar_visibility = v;
        self
    }

    pub fn vertical_scroll_bar_visibility(mut self, v: ScrollViewScrollBarVisibility) -> Self {
        self.vertical_scroll_bar_visibility = v;
        self
    }

    pub fn content_orientation(mut self, v: ScrollViewContentOrientation) -> Self {
        self.content_orientation = v;
        self
    }

    /// Callback invoked once after the native `ScrollView` is created.
    pub fn on_ready(mut self, f: impl Fn(ScrollViewHandle) + 'static) -> Self {
        self.mounted = Some(Callback::new(move |native| f(ScrollViewHandle(native))));
        self
    }

    /// Callback invoked when the ScrollView's layout size changes (width,
    /// height in DIPs). Also fires once after the first layout pass.
    pub fn on_resize(mut self, f: impl Fn(f64, f64) + 'static) -> Self {
        let f = Rc::new(f);
        let prev = self.mounted.take();
        self.mounted = Some(Callback::new(move |native: windows_core::IInspectable| {
            if let Some(ref cb) = prev {
                cb.invoke(native.clone());
            }
            if let Ok(fe) = native.cast::<crate::bindings::IFrameworkElement>() {
                let f = f.clone();
                let revoker: Rc<RefCell<Option<windows_core::EventRevoker>>> =
                    Rc::new(RefCell::new(None));
                let r = fe.add_SizeChanged(move |_sender, args| {
                    if let Some(args) = args.as_ref()
                        && let Ok(s) = args.get_NewSize()
                    {
                        f(s.Width as f64, s.Height as f64);
                    }
                });
                if let Ok(revoker_val) = r {
                    *revoker.borrow_mut() = Some(revoker_val);
                    std::mem::forget(revoker);
                }
            }
        }));
        self
    }
}

impl Widget for ScrollViewWidget {
    widget_header!(ControlKind::ScrollView);
    fn bindings(&self) -> PropBindings {
        vec![
            Binding::Prop(
                Prop::HorizontalScrollBarVisibility,
                PropValue::ScrollViewScrollBarVis(self.horizontal_scroll_bar_visibility),
            ),
            Binding::Prop(
                Prop::VerticalScrollBarVisibility,
                PropValue::ScrollViewScrollBarVis(self.vertical_scroll_bar_visibility),
            ),
        ]
    }
    fn children(&self) -> Children<'_> {
        Children::PositionalSingle(&self.child)
    }
    fn on_mounted_callback(&self) -> Option<&Callback<windows_core::IInspectable>> {
        self.mounted.as_ref()
    }
}

pub fn scroll_view(child: impl Into<Element>) -> ScrollViewWidget {
    ScrollViewWidget::new(child)
}

use dioxus::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    PanelLeft,
    Sparkles,
    ChevronDown,
    ChevronUp,
    ChevronLeft,
    ChevronRight,
    Settings2,
    ArrowLeftRight,
    ArrowRightToLine,
    Eye,
    DollarSign,
    Undo2,
    Redo2,
    ShoppingCart,
    ListFilter,
    Search,
    SlidersHorizontal,
    Globe,
    X,
    Plus,
    Check,
    CheckCheck,
    FilePlus2,
    Trash2,
    Inbox,
    Archive,
    ArrowUpRight,
    GripVertical,
    ExternalLink,
    Copy,
    Download,
    Upload,
    Database,
    FileSpreadsheet,
    RotateCcw,
    BookOpen,
    Palette,
    Tag,
    Info,
    Layers,
    AlertCircle,
    CheckCircle2,
    Grid2x2,
    CheckCircle,
}

#[component]
pub fn Icon(
    kind: IconKind,
    #[props(default = 15)] size: u32,
    #[props(default)] class: String,
) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "{size}",
            height: "{size}",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.85",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            class: "{class}",
            "aria-hidden": "true",
            match kind {
                IconKind::PanelLeft => rsx! {
                    rect { width: "18", height: "18", x: "3", y: "3", rx: "2" }
                    path { d: "M9 3v18" }
                },
                IconKind::Sparkles => rsx! {
                    path { d: "M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z" }
                    path { d: "M20 3v4" }
                    path { d: "M22 5h-4" }
                    path { d: "M4 17v2" }
                    path { d: "M5 18H3" }
                },
                IconKind::ChevronDown => rsx! {
                    path { d: "m6 9 6 6 6-6" }
                },
                IconKind::ChevronUp => rsx! {
                    path { d: "m18 15-6-6-6 6" }
                },
                IconKind::ChevronLeft => rsx! {
                    path { d: "m15 18-6-6 6-6" }
                },
                IconKind::ChevronRight => rsx! {
                    path { d: "m9 18 6-6-6-6" }
                },
                IconKind::Settings2 => rsx! {
                    path { d: "M20 7h-9" }
                    path { d: "M14 17H5" }
                    circle { cx: "17", cy: "17", r: "3" }
                    circle { cx: "7", cy: "7", r: "3" }
                },
                IconKind::ArrowLeftRight => rsx! {
                    path { d: "M8 3 4 7l4 4" }
                    path { d: "M4 7h16" }
                    path { d: "m16 21 4-4-4-4" }
                    path { d: "M20 17H4" }
                },
                IconKind::ArrowRightToLine => rsx! {
                    path { d: "M17 12H3" }
                    path { d: "m11 18 6-6-6-6" }
                    path { d: "M21 5v14" }
                },
                IconKind::Eye => rsx! {
                    path { d: "M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0" }
                    circle { cx: "12", cy: "12", r: "3" }
                },
                IconKind::DollarSign => rsx! {
                    line { x1: "12", x2: "12", y1: "2", y2: "22" }
                    path { d: "M17 5H9.5a3.5 3.5 0 0 0 0 7h5a3.5 3.5 0 0 1 0 7H6" }
                },
                IconKind::Undo2 => rsx! {
                    path { d: "M9 14 4 9l5-5" }
                    path { d: "M4 9h10.5a5.5 5.5 0 0 1 5.5 5.5 5.5 5.5 0 0 1-5.5 5.5H11" }
                },
                IconKind::Redo2 => rsx! {
                    path { d: "m15 14 5-5-5-5" }
                    path { d: "M20 9H9.5A5.5 5.5 0 0 0 4 14.5 5.5 5.5 0 0 0 9.5 20H13" }
                },
                IconKind::ShoppingCart => rsx! {
                    circle { cx: "8", cy: "21", r: "1" }
                    circle { cx: "19", cy: "21", r: "1" }
                    path { d: "M2.05 2.05h2l2.66 12.42a2 2 0 0 0 2 1.58h9.78a2 2 0 0 0 1.95-1.57l1.65-7.43H5.12" }
                },
                IconKind::ListFilter => rsx! {
                    path { d: "M3 6h18" }
                    path { d: "M7 12h10" }
                    path { d: "M10 18h4" }
                },
                IconKind::Search => rsx! {
                    circle { cx: "11", cy: "11", r: "8" }
                    path { d: "m21 21-4.3-4.3" }
                },
                IconKind::SlidersHorizontal => rsx! {
                    line { x1: "21", x2: "14", y1: "4", y2: "4" }
                    line { x1: "10", x2: "3", y1: "4", y2: "4" }
                    line { x1: "21", x2: "12", y1: "12", y2: "12" }
                    line { x1: "8", x2: "3", y1: "12", y2: "12" }
                    line { x1: "21", x2: "16", y1: "20", y2: "20" }
                    line { x1: "12", x2: "3", y1: "20", y2: "20" }
                    line { x1: "14", x2: "14", y1: "2", y2: "6" }
                    line { x1: "8", x2: "8", y1: "10", y2: "14" }
                    line { x1: "16", x2: "16", y1: "18", y2: "22" }
                },
                IconKind::Globe => rsx! {
                    circle { cx: "12", cy: "12", r: "10" }
                    path { d: "M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20" }
                    path { d: "M2 12h20" }
                },
                IconKind::X => rsx! {
                    path { d: "M18 6 6 18" }
                    path { d: "m6 6 12 12" }
                },
                IconKind::Plus => rsx! {
                    path { d: "M5 12h14" }
                    path { d: "M12 5v14" }
                },
                IconKind::Check => rsx! {
                    path { d: "M20 6 9 17l-5-5" }
                },
                IconKind::CheckCheck => rsx! {
                    path { d: "M18 6 7 17l-5-5" }
                    path { d: "m22 10-7.5 7.5L13 16" }
                },
                IconKind::FilePlus2 => rsx! {
                    path { d: "M4 22h14a2 2 0 0 0 2-2V7l-5-5H6a2 2 0 0 0-2 2v4" }
                    path { d: "M14 2v4a2 2 0 0 0 2 2h4" }
                    path { d: "M3 15h6" }
                    path { d: "M6 12v6" }
                },
                IconKind::Trash2 => rsx! {
                    path { d: "M3 6h18" }
                    path { d: "M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6" }
                    path { d: "M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2" }
                    line { x1: "10", x2: "10", y1: "11", y2: "17" }
                    line { x1: "14", x2: "14", y1: "11", y2: "17" }
                },
                IconKind::Inbox => rsx! {
                    polyline { points: "22 12 16 12 14 15 10 15 8 12 2 12" }
                    path { d: "M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z" }
                },
                IconKind::Archive => rsx! {
                    rect { width: "20", height: "5", x: "2", y: "3", rx: "1" }
                    path { d: "M4 8v11a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8" }
                    path { d: "M10 12h4" }
                },
                IconKind::ArrowUpRight => rsx! {
                    path { d: "M7 7h10v10" }
                    path { d: "M7 17 17 7" }
                },
                IconKind::GripVertical => rsx! {
                    circle { cx: "9", cy: "12", r: "1" }
                    circle { cx: "9", cy: "5", r: "1" }
                    circle { cx: "9", cy: "19", r: "1" }
                    circle { cx: "15", cy: "12", r: "1" }
                    circle { cx: "15", cy: "5", r: "1" }
                    circle { cx: "15", cy: "19", r: "1" }
                },
                IconKind::ExternalLink => rsx! {
                    path { d: "M15 3h6v6" }
                    path { d: "M10 14 21 3" }
                    path { d: "M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" }
                },
                IconKind::Copy => rsx! {
                    rect { width: "14", height: "14", x: "8", y: "8", rx: "2", ry: "2" }
                    path { d: "M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2" }
                },
                IconKind::Download => rsx! {
                    path { d: "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" }
                    polyline { points: "7 10 12 15 17 10" }
                    line { x1: "12", x2: "12", y1: "15", y2: "3" }
                },
                IconKind::Upload => rsx! {
                    path { d: "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" }
                    polyline { points: "17 8 12 3 7 8" }
                    line { x1: "12", x2: "12", y1: "3", y2: "15" }
                },
                IconKind::Database => rsx! {
                    ellipse { cx: "12", cy: "5", rx: "9", ry: "3" }
                    path { d: "M3 5V19A9 3 0 0 0 21 19V5" }
                    path { d: "M3 12A9 3 0 0 0 21 12" }
                },
                IconKind::FileSpreadsheet => rsx! {
                    path { d: "M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z" }
                    path { d: "M14 2v4a2 2 0 0 0 2 2h4" }
                    path { d: "M8 13h2" }
                    path { d: "M14 13h2" }
                    path { d: "M8 17h2" }
                    path { d: "M14 17h2" }
                },
                IconKind::RotateCcw => rsx! {
                    path { d: "M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" }
                    path { d: "M3 3v5h5" }
                },
                IconKind::BookOpen => rsx! {
                    path { d: "M12 7v14" }
                    path { d: "M3 18a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h5a4 4 0 0 1 4 4 4 4 0 0 1 4-4h5a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1h-6a3 3 0 0 0-3 3 3 3 0 0 0-3-3z" }
                },
                IconKind::Palette => rsx! {
                    circle { cx: "13.5", cy: "6.5", r: ".5", fill: "currentColor" }
                    circle { cx: "17.5", cy: "10.5", r: ".5", fill: "currentColor" }
                    circle { cx: "8.5", cy: "7.5", r: ".5", fill: "currentColor" }
                    circle { cx: "6.5", cy: "12.5", r: ".5", fill: "currentColor" }
                    path { d: "M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10c.926 0 1.648-.746 1.648-1.688 0-.437-.18-.835-.437-1.125-.29-.289-.438-.652-.438-1.125a1.64 1.64 0 0 1 1.668-1.668h1.996c3.051 0 5.555-2.503 5.555-5.554C21.965 6.012 17.461 2 12 2z" }
                },
                IconKind::Tag => rsx! {
                    path { d: "M12.586 2.586A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l6.58-6.58a2.426 2.426 0 0 0 0-3.42z" }
                    circle { cx: "7.5", cy: "7.5", r: ".5", fill: "currentColor" }
                },
                IconKind::Info => rsx! {
                    circle { cx: "12", cy: "12", r: "10" }
                    path { d: "M12 16v-4" }
                    path { d: "M12 8h.01" }
                },
                IconKind::Layers => rsx! {
                    path { d: "m12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83Z" }
                    path { d: "m22 17.65-9.17 4.16a2 2 0 0 1-1.66 0L2 17.65" }
                    path { d: "m22 12.65-9.17 4.16a2 2 0 0 1-1.66 0L2 12.65" }
                },
                IconKind::AlertCircle => rsx! {
                    circle { cx: "12", cy: "12", r: "10" }
                    line { x1: "12", x2: "12", y1: "8", y2: "12" }
                    line { x1: "12", x2: "12.01", y1: "16", y2: "16" }
                },
                IconKind::CheckCircle2 => rsx! {
                    circle { cx: "12", cy: "12", r: "10" }
                    path { d: "m9 12 2 2 4-4" }
                },
                IconKind::Grid2x2 => rsx! {
                    rect { width: "18", height: "18", x: "3", y: "3", rx: "2" }
                    path { d: "M3 12h18" }
                    path { d: "M12 3v18" }
                },
                IconKind::CheckCircle => rsx! {
                    path { d: "M21.801 10A10 10 0 1 1 17 3.335" }
                    path { d: "m9 11 3 3L22 4" }
                },
            }
        }
    }
}

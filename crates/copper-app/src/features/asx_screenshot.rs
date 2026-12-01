//! Feature 20: Screenshot — stepped modal.
//! 1) Full Screen | Current Area
//! 2) Back → PDF | JPG | PNG → Capture → save dialog

use crate::actions::{Command, register_action, register_command};
use crate::features::asx_safety;
use crate::shell::{GtkShell, Shell};
use copper_core::settings::keys;
use copper_core::TabId;
use copper_engine::{PageView, SnapshotRegion};
use gtk4 as gtk;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Region {
    Full,
    Visible,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Format {
    Png,
    Jpg,
    Pdf,
}

impl Format {
    fn ext(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpg => "jpg",
            Self::Pdf => "pdf",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Png => "PNG",
            Self::Jpg => "JPG",
            Self::Pdf => "PDF",
        }
    }
}

fn default_region(shell: &Shell) -> Region {
    match shell.settings().string(keys::SCREENSHOT_DEFAULT_REGION) {
        Some("visible") => Region::Visible,
        _ => Region::Full,
    }
}

fn default_format(shell: &Shell) -> Format {
    match shell.settings().string(keys::SCREENSHOT_DEFAULT_FORMAT) {
        Some("jpg") | Some("jpeg") => Format::Jpg,
        Some("pdf") => Format::Pdf,
        _ => Format::Png,
    }
}

fn jpg_quality(shell: &Shell) -> u8 {
    shell
        .settings()
        .number(keys::SCREENSHOT_JPG_QUALITY)
        .map(|n| n.round() as u64)
        .unwrap_or(90)
        .clamp(1, 100) as u8
}

fn pictures_or_downloads() -> PathBuf {
    let home = copper_core::platform::home_dir().unwrap_or_else(|| PathBuf::from("."));
    let pics = home.join("Pictures");
    if pics.is_dir() {
        pics
    } else {
        home.join("Downloads")
    }
}

fn safe_title(shell: &Shell) -> String {
    let title = shell
        .browser()
        .active()
        .map(|t| t.title.clone())
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| "page".into());
    title
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .take(40)
        .collect()
}

/// Open the Screenshot modal (region → format, with Back).
pub fn open_popover(shell: &Shell, _parent: Option<&impl glib::object::IsA<gtk::Widget>>) {
    open_for_active(shell);
}

/// Palette / shortcut / menu entry.
pub fn open_for_active(shell: &Shell) {
    if !screenshot_enabled(shell) {
        return;
    }
    let Some(id) = shell.active_id() else {
        shell.toast("No page to capture");
        return;
    };
    if shell.browser().tab(&id).is_some_and(|t| t.sleeping) {
        shell.toast("Restore the tab first.");
        return;
    }
    if shell.active_page().is_none() {
        shell.toast("Restore the tab first.");
        return;
    }

    let region = Rc::new(Cell::new(default_region(shell)));
    let format = Rc::new(Cell::new(default_format(shell)));

    let dialog = adw::Dialog::new();
    dialog.set_title("Screenshot");
    dialog.set_content_width(340);

    let view = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    header.set_show_end_title_buttons(true);
    view.add_top_bar(&header);

    let stack = gtk::Stack::new();
    stack.set_transition_type(gtk::StackTransitionType::SlideLeftRight);
    stack.set_vhomogeneous(false);

    // —— Step 1: region ——
    let step_region = gtk::Box::new(gtk::Orientation::Vertical, 10);
    step_region.set_margin_top(16);
    step_region.set_margin_bottom(16);
    step_region.set_margin_start(16);
    step_region.set_margin_end(16);

    let region_lab = gtk::Label::new(Some("What to capture"));
    region_lab.add_css_class("heading");
    region_lab.set_xalign(0.0);
    step_region.append(&region_lab);

    let full_btn = gtk::Button::with_label("Full Screen");
    full_btn.add_css_class("pill");
    let area_btn = gtk::Button::with_label("Current Area");
    area_btn.add_css_class("pill");
    step_region.append(&full_btn);
    step_region.append(&area_btn);

    let cancel1 = gtk::Button::with_label("Cancel");
    cancel1.add_css_class("flat");
    cancel1.set_halign(gtk::Align::End);
    step_region.append(&cancel1);

    // —— Step 2: format ——
    let step_format = gtk::Box::new(gtk::Orientation::Vertical, 10);
    step_format.set_margin_top(16);
    step_format.set_margin_bottom(16);
    step_format.set_margin_start(16);
    step_format.set_margin_end(16);

    let fmt_lab = gtk::Label::new(Some("Save as"));
    fmt_lab.add_css_class("heading");
    fmt_lab.set_xalign(0.0);
    step_format.append(&fmt_lab);

    let region_summary = gtk::Label::new(None);
    region_summary.add_css_class("dim-label");
    region_summary.set_xalign(0.0);
    step_format.append(&region_summary);

    let png_btn = gtk::ToggleButton::with_label("PNG");
    let jpg_btn = gtk::ToggleButton::with_label("JPG");
    let pdf_btn = gtk::ToggleButton::with_label("PDF");
    jpg_btn.set_group(Some(&png_btn));
    pdf_btn.set_group(Some(&png_btn));
    match format.get() {
        Format::Png => png_btn.set_active(true),
        Format::Jpg => jpg_btn.set_active(true),
        Format::Pdf => pdf_btn.set_active(true),
    }
    let fmt_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    fmt_row.append(&png_btn);
    fmt_row.append(&jpg_btn);
    fmt_row.append(&pdf_btn);
    step_format.append(&fmt_row);

    {
        let format = format.clone();
        png_btn.connect_toggled(move |b| {
            if b.is_active() {
                format.set(Format::Png);
            }
        });
    }
    {
        let format = format.clone();
        jpg_btn.connect_toggled(move |b| {
            if b.is_active() {
                format.set(Format::Jpg);
            }
        });
    }
    {
        let format = format.clone();
        pdf_btn.connect_toggled(move |b| {
            if b.is_active() {
                format.set(Format::Pdf);
            }
        });
    }

    let actions2 = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let back = gtk::Button::with_label("Back");
    back.add_css_class("flat");
    let cancel2 = gtk::Button::with_label("Cancel");
    cancel2.add_css_class("flat");
    let capture = gtk::Button::with_label("Capture");
    capture.add_css_class("suggested-action");
    let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    actions2.append(&back);
    actions2.append(&spacer);
    actions2.append(&cancel2);
    actions2.append(&capture);
    step_format.append(&actions2);

    stack.add_named(&step_region, Some("region"));
    stack.add_named(&step_format, Some("format"));
    stack.set_visible_child_name("region");
    view.set_content(Some(&stack));
    dialog.set_child(Some(&view));

    let dialog_c = dialog.clone();
    cancel1.connect_clicked(move |_| {
        dialog_c.close();
    });
    let dialog_c2 = dialog.clone();
    cancel2.connect_clicked(move |_| {
        dialog_c2.close();
    });

    let go_format = Rc::new({
        let stack = stack.clone();
        let region = region.clone();
        let region_summary = region_summary.clone();
        move |r: Region| {
            region.set(r);
            let label = match r {
                Region::Full => "Full Screen",
                Region::Visible => "Current Area",
            };
            region_summary.set_text(&format!("Region: {label}"));
            stack.set_visible_child_name("format");
        }
    });
    {
        let go = go_format.clone();
        full_btn.connect_clicked(move |_| go(Region::Full));
    }
    {
        let go = go_format;
        area_btn.connect_clicked(move |_| go(Region::Visible));
    }

    {
        let stack = stack.clone();
        back.connect_clicked(move |_| {
            stack.set_visible_child_name("region");
        });
    }

    let weak = shell.downgrade();
    let dialog_cap = dialog.clone();
    let region_c = region.clone();
    let format_c = format.clone();
    capture.connect_clicked(move |_| {
        dialog_cap.close();
        let Some(s) = weak.upgrade() else {
            return;
        };
        run_capture(&s, region_c.get(), format_c.get());
    });

    dialog.present(Some(shell.window()));
}

fn run_capture(shell: &Shell, region: Region, format: Format) {
    let Some(page) = shell.active_page() else {
        shell.toast("Restore the tab first.");
        return;
    };
    if shell.browser().active().is_some_and(|t| t.sleeping) {
        shell.toast("Restore the tab first.");
        return;
    }
    let snap_region = match region {
        Region::Full => SnapshotRegion::FullDocument,
        Region::Visible => SnapshotRegion::Visible,
    };
    let region_tag = match region {
        Region::Full => "full",
        Region::Visible => "visible",
    };
    let quality = jpg_quality(shell);
    let title = safe_title(shell);
    let initial = format!("{title}-{region_tag}.{}", format.ext());
    let folder = pictures_or_downloads();
    let weak = shell.downgrade();

    glib::spawn_future_local(async move {
        let shot = match page.snapshot(snap_region).await {
            Ok(s) => s,
            Err(e) => {
                if let Some(s) = weak.upgrade() {
                    let msg = if matches!(region, Region::Full) {
                        format!("Capture failed. Try Current Area. ({e})")
                    } else {
                        format!("Capture failed: {e}")
                    };
                    s.toast(&msg);
                }
                return;
            }
        };
        let bytes = match encode_shot(&shot.png, shot.width, shot.height, format, quality) {
            Ok(b) => b,
            Err(e) => {
                if let Some(s) = weak.upgrade() {
                    s.toast(&format!("Encode failed: {e}"));
                }
                return;
            }
        };
        let Some(s) = weak.upgrade() else { return };

        let filter = gtk::FileFilter::new();
        filter.set_name(Some(format.label()));
        filter.add_suffix(format.ext());
        let dialog = gtk::FileDialog::builder()
            .title(format!("Save Screenshot ({})", format.label()))
            .initial_name(&initial)
            .default_filter(&filter)
            .build();
        dialog.set_initial_folder(Some(&gtk::gio::File::for_path(&folder)));
        let win = s.window().clone();
        let weak2 = weak.clone();
        dialog.save(Some(&win), None::<&gtk::gio::Cancellable>, move |result| {
            let Some(s) = weak2.upgrade() else { return };
            match result {
                Ok(file) => {
                    let path = file.path().unwrap_or_else(|| folder.join(&initial));
                    let path = ensure_ext(&path, format.ext());
                    match std::fs::write(&path, &bytes) {
                        Ok(()) => {
                            let name = path
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("screenshot");
                            let size = human_size(bytes.len());
                            s.toast(&format!("Saved: {name} ({size})"));
                        }
                        Err(e) => s.toast(&format!("Write failed: {e}")),
                    }
                }
                Err(_) => {}
            }
        });
    });
}

fn ensure_ext(path: &Path, ext: &str) -> PathBuf {
    match path.extension().and_then(|e| e.to_str()) {
        Some(e) if e.eq_ignore_ascii_case(ext) => path.to_path_buf(),
        _ => path.with_extension(ext),
    }
}

fn human_size(n: usize) -> String {
    if n < 1024 {
        format!("{n} B")
    } else if n < 1024 * 1024 {
        format!("{:.1} KB", n as f64 / 1024.0)
    } else {
        format!("{:.1} MB", n as f64 / (1024.0 * 1024.0))
    }
}

fn encode_shot(
    png: &[u8],
    width: u32,
    height: u32,
    format: Format,
    quality: u8,
) -> Result<Vec<u8>, String> {
    match format {
        Format::Png => Ok(png.to_vec()),
        Format::Jpg => png_to_jpeg(png, quality),
        Format::Pdf => {
            let jpeg = png_to_jpeg(png, quality.max(85))?;
            jpeg_to_pdf(&jpeg, width, height)
        }
    }
}

fn png_to_jpeg(png_bytes: &[u8], quality: u8) -> Result<Vec<u8>, String> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(png_bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    buf.truncate(info.buffer_size());
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::Rgb => buf
            .chunks_exact(3)
            .flat_map(|c| [c[0], c[1], c[2], 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => buf
            .chunks_exact(2)
            .flat_map(|c| [c[0], c[0], c[0], c[1]])
            .collect(),
        png::ColorType::Grayscale => buf.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return Err("indexed PNG".into()),
    };
    let rgb: Vec<u8> = rgba
        .chunks_exact(4)
        .flat_map(|c| {
            let a = u32::from(c[3]);
            let over = |ch: u8| ((u32::from(ch) * a + 255 * (255 - a)) / 255) as u8;
            [over(c[0]), over(c[1]), over(c[2])]
        })
        .collect();
    let w = u16::try_from(info.width).map_err(|_| "too wide for JPEG")?;
    let h = u16::try_from(info.height).map_err(|_| "too tall for JPEG")?;
    let mut out = Vec::new();
    jpeg_encoder::Encoder::new(&mut out, quality.clamp(1, 100))
        .encode(&rgb, w, h, jpeg_encoder::ColorType::Rgb)
        .map_err(|e| e.to_string())?;
    Ok(out)
}

/// Minimal single-page PDF wrapping a JPEG as an image XObject.
fn jpeg_to_pdf(jpeg: &[u8], width: u32, height: u32) -> Result<Vec<u8>, String> {
    let w = width.max(1);
    let h = height.max(1);
    let content = format!("q\n{w} 0 0 {h} 0 0 cm\n/Im0 Do\nQ\n");
    let content_len = content.len();
    let jpeg_len = jpeg.len();

    let mut pdf = Vec::with_capacity(jpeg_len + 512);
    let mut offsets = Vec::with_capacity(6);
    let mut write_obj = |pdf: &mut Vec<u8>, body: &[u8]| {
        offsets.push(pdf.len());
        pdf.extend_from_slice(body);
    };

    pdf.extend_from_slice(b"%PDF-1.4\n");
    write_obj(&mut pdf, b"1 0 obj<< /Type /Catalog /Pages 2 0 R >>endobj\n");
    write_obj(
        &mut pdf,
        b"2 0 obj<< /Type /Pages /Kids [3 0 R] /Count 1 >>endobj\n",
    );
    let page = format!(
        "3 0 obj<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w} {h}] \
         /Contents 4 0 R /Resources << /XObject << /Im0 5 0 R >> >> >>endobj\n"
    );
    write_obj(&mut pdf, page.as_bytes());
    let contents =
        format!("4 0 obj<< /Length {content_len} >>stream\n{content}endstream\nendobj\n");
    write_obj(&mut pdf, contents.as_bytes());

    offsets.push(pdf.len());
    let img_hdr = format!(
        "5 0 obj<< /Type /XObject /Subtype /Image /Width {w} /Height {h} \
         /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode \
         /Length {jpeg_len} >>stream\n"
    );
    pdf.extend_from_slice(img_hdr.as_bytes());
    pdf.extend_from_slice(jpeg);
    pdf.extend_from_slice(b"\nendstream\nendobj\n");

    let xref_at = pdf.len();
    let n = offsets.len() + 1;
    pdf.extend_from_slice(format!("xref\n0 {n}\n").as_bytes());
    pdf.extend_from_slice(b"0000000000 65535 f \n");
    for off in &offsets {
        pdf.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!("trailer<< /Size {n} /Root 1 0 R >>\nstartxref\n{xref_at}\n").as_bytes(),
    );
    pdf.extend_from_slice(b"%%EOF\n");
    Ok(pdf)
}

pub fn screenshot_enabled(shell: &Shell) -> bool {
    asx_safety::feature_on(shell, keys::FEATURE_FULL_PAGE_SHOT)
        || asx_safety::feature_on(shell, keys::FEATURE_SCREENSHOT)
}

pub fn register(shell: &Shell) {
    if !screenshot_enabled(shell) {
        return;
    }
    register_action(shell, "screenshot", &["<Control><Shift>p"], open_for_active);
    register_action(shell, "full-page-shot", &[], open_for_active);
    register_command(
        shell,
        Command::new(
            "screenshot",
            "Screenshot",
            "camera-photo-symbolic",
            open_for_active,
        )
        .shortcut("Ctrl+Shift+P")
        .when(|s| s.active_id().is_some()),
    );
}

/// Tab-menu / action-with-id: select tab then open modal.
pub fn for_tab(shell: &Shell, id: &TabId) {
    let _ = shell.select(id);
    open_for_active(shell);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jpeg_pdf_round_minimal() {
        let rgb = [255u8, 0, 0];
        let mut jpeg = Vec::new();
        jpeg_encoder::Encoder::new(&mut jpeg, 90)
            .encode(&rgb, 1, 1, jpeg_encoder::ColorType::Rgb)
            .unwrap();
        let pdf = jpeg_to_pdf(&jpeg, 1, 1).unwrap();
        assert!(pdf.starts_with(b"%PDF-1.4"));
        assert!(
            pdf.windows(5).any(|w| w == b"%%EOF"),
            "missing %%EOF trailer"
        );
    }
}

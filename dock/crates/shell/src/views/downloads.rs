// Lưu Ly Desktop 3.3 · modified 2026-12-29. See LUULY.md.
use crate::{state::*, ui::*};
use smooth_core::{desk, rect};
pub fn draw(ui: &mut Ui) {
    let st = ui.st;
    let c = ui.c;
    let mut a = ui.p.area().inset(14., 12.);
    let mut head = a.cut_top(38.);
    ui.icon_button(
        head.cut_right(33.).center(30., 30.),
        g::CLOSE,
        "Đóng",
        Act::Close,
    );
    ui.icon_button(
        head.cut_right(34.).center(30., 30.),
        g::REFRESH,
        "Làm mới",
        Act::ReloadDownloads,
    )
    .tip = Some("Làm mới".into());
    ui.p.icon(g::DOWNLOAD, head.cut_left(32.), 18., c.accent);
    ui.text("Tải xuống", head, 17., 600, c.text);
    let tabs=a.cut_top(39.);
    for (idx,(area,title)) in tabs.columns(4,3.).into_iter()
        .zip(["Tất cả","Tài liệu","Ảnh","Tệp nén"]).enumerate(){
        let kind=if idx==st.file_tab {Kind::Primary}else{Kind::Quiet};
        ui.button(area.inset(0.,3.),None,title,kind,Act::FileTab(idx));
    }
    let foot = a.cut_bottom(45.);
    ui.button(
        foot.inset(2., 4.),
        Some(g::FOLDER),
        "Mở thư mục",
        Kind::Primary,
        Act::DownloadsFolder,
    );
    ui.text(
        if st.downloading { "Đang cập nhật…" } else { "Kéo để sao chép  ·  Shift + kéo để di chuyển" },
        a.cut_top(27.).inset(6., 0.),
        12.,
        400,
        c.dim,
    );
    let items=st.downloads.tab(st.file_tab);
    if items.is_empty() {
        let msg = if st.downloading {
            "Đang tìm tệp mới…"
        } else if st.download_error {
            "Không đọc được thư mục"
        } else {
            if st.file_tab==0 {"Chưa có tệp tải xong"}else{"Chưa có tệp thuộc nhóm này"}
        };
        ui.center(msg, a, 13., 500, c.dim);
        return;
    }
    ui.out.body = Some((a, items.len() as f32 * 54.));
}
pub fn body(ui: &mut Ui) {
    let mut a = ui.p.area();
    for (i, f) in ui.st.downloads.tab(ui.st.file_tab).iter().enumerate() {
        let mut r = a.cut_top(54.).inset(1., 2.);
        let spot = ui.spot(r, &f.name, 13., Act::Reveal(f.path.clone()));
        spot.alt = Act::Open(What::Menu(Menu::File(f.path.clone())));
        spot.tip = Some(f.name.clone());
        r.cut_left(8.);
        ui.picture(
            &IconRef::File(f.path.clone()),
            r.cut_left(38.).center(30., 30.),
        );
        r.cut_left(8.);
        let grip = r.cut_right(30.);
        for x in [-2.5, 2.5] {
            for y in [-5., 0., 5.] {
                ui.p.circle(grip.cx() + x, grip.cy() + y, 1.35, ui.c.dim);
            }
        }
        ui.text(&f.name, rect(r.x, r.y + 4., r.w, 23.), 13., 600, ui.c.text);
        let meta = if i == 0 {
            format!("Mới nhất  ·  {}", desk::size(f.bytes))
        } else {
            desk::size(f.bytes)
        };
        ui.text(
            &meta,
            rect(r.x, r.y + 25., r.w, 20.),
            11.5,
            400,
            if i == 0 { ui.c.accent } else { ui.c.dim },
        );
    }
}

#![cfg(feature = "cairo")]
use tillroll::*;

fn draw(blocks: &[Block], paper: &Paper) -> Rendered {
    render(blocks, paper, &mut Fonts::cairo()).unwrap()
}

/// The first and last black column.
fn ink(b: &Bitmap) -> (u32, u32) {
    ink_in(b, 0, b.height())
}

fn ink_in(b: &Bitmap, y0: u32, y1: u32) -> (u32, u32) {
    let black = |x: &u32| (y0..y1).any(|y| b.is_black(*x, y));
    let first = (0..b.width()).find(black).expect("some ink");
    (first, (0..b.width()).rev().find(black).unwrap())
}

fn receipt() -> Vec<Block> {
    let body = TextStyle::default();
    vec![
        Block::text(
            "مقهى النيل Nile Café",
            TextStyle::new(40.0).bold().centered(),
        ),
        Block::boxed("#42", TextStyle::new(64.0).bold()),
        Block::Gap(12),
        Block::row("قهوة تركي (Latte) كبير", "55.00 ج.م", body),
        Block::row(
            "Iced Spanish Latte with oat milk and an extra shot",
            "120.00",
            body,
        ),
        Block::text("بدون سكر، extra hot", TextStyle::new(26.0).indent(24)),
        Block::Rule,
        Block::row("الإجمالي", "175.00", TextStyle::new(38.0).bold()),
        Block::qr("https://example.com/r/42"),
    ]
}

#[test]
fn ink_stays_inside_the_margins_on_both_papers_and_directions() {
    for paper in [Paper::mm80(), Paper::mm58()] {
        for paper in [paper.clone(), paper.rtl()] {
            let drawn = draw(&receipt(), &paper);
            assert_eq!(drawn.bitmap.width(), paper.width);
            assert_eq!(drawn.missing, Vec::<String>::new());
            let (left, right) = ink(&drawn.bitmap);
            // Letters may lean a few dots into the margin, never off the paper.
            let margin = (16 * paper.width / 576) as i32;
            assert!(left as i32 >= margin - 4, "{paper:?}: {left}");
            assert!(
                (right as i32) < paper.width as i32 - margin + 4,
                "{paper:?}: {right}"
            );
        }
    }
}

#[test]
fn a_label_stands_where_the_paper_is_read_from() {
    for label in ["Total", "الإجمالي"] {
        let row = [Block::row(label, "", TextStyle::default())];
        assert!(ink(&draw(&row, &Paper::mm80()).bitmap).1 < 288, "{label}");
        assert!(
            ink(&draw(&row, &Paper::mm80().rtl()).bitmap).0 > 288,
            "{label}"
        );
    }
}

#[test]
fn centred_text_is_centred_in_either_script_and_on_every_line() {
    let long = "شكرا لزيارتكم ونتمنى أن نراكم مرة أخرى قريبا في فرعنا الجديد";
    for text in ["Thank you", "شكرا لكم", long] {
        let b = draw(
            &[Block::text(text, TextStyle::default().centered())],
            &Paper::mm80(),
        )
        .bitmap;
        // Split at blank rows, so a letter's tail stays with its own line.
        let blank = |y: &u32| (0..b.width()).all(|x| !b.is_black(x, *y));
        let mut y = 0;
        while let Some(top) = (y..b.height()).find(|y| !blank(y)) {
            let end = (top..b.height()).find(blank).unwrap();
            let (left, right) = ink_in(&b, top, end);
            let off = (left + right) as i32 / 2 - 288;
            // A lone dot under a letter is a band of its own.
            if right - left > 60 {
                assert!(off.abs() <= 6, "{text}: {off} dots off centre");
            }
            y = end;
        }
    }
}

#[test]
fn arabic_letters_join() {
    // Joined, the word is one shape and narrower than its letters apart.
    let width = |t: &str| {
        let (a, b) = ink(&draw(&[Block::text(t, TextStyle::default())], &Paper::mm80()).bitmap);
        b - a
    };
    assert!(width("سيستم") < width("س ي س ت م") * 3 / 4);
}

#[test]
fn a_long_value_does_not_run_over_its_label() {
    let value = "a very long value that takes more than one whole line of the paper";
    for paper in [Paper::mm80(), Paper::mm80().rtl()] {
        let with = draw(&[Block::row("Label", value, TextStyle::default())], &paper).bitmap;
        let alone = draw(&[Block::row("", value, TextStyle::default())], &paper).bitmap;
        let (left, right) = ink(&alone);
        let label = draw(&[Block::row("Label", "", TextStyle::default())], &paper).bitmap;
        let (label_left, label_right) = ink(&label);
        assert!(label_right < left || label_left > right);
        assert_eq!(with.height(), alone.height());
    }
}

#[test]
fn the_same_receipt_always_gives_the_same_image() {
    let mut fonts = Fonts::cairo();
    let paper = Paper::mm80().rtl();
    let first = render(&receipt(), &paper, &mut fonts).unwrap();
    // Reused fonts (warm) and fresh ones agree.
    assert_eq!(first, render(&receipt(), &paper, &mut fonts).unwrap());
    assert_eq!(first, draw(&receipt(), &paper));
}

#[test]
fn a_character_no_font_has_is_reported_once() {
    let drawn = draw(
        &[Block::text("咖啡 咖", TextStyle::default())],
        &Paper::mm80(),
    );
    assert_eq!(drawn.missing, ["咖", "啡"]);
}

fn png(w: u32, h: u32, ink: impl Fn(u32, u32) -> bool) -> Vec<u8> {
    let img =
        image::GrayImage::from_fn(w, h, |x, y| image::Luma([if ink(x, y) { 0 } else { 255 }]));
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

#[test]
fn a_wide_image_is_fitted_not_cut() {
    // Two bars at the far ends: both must still be there.
    let file = png(1600, 200, |x, _| !(100..1500).contains(&x));
    let image = Block::Image {
        file,
        max_width: 2000,
        max_height: 216,
    };
    let b = draw(&[image], &Paper::mm80()).bitmap;
    let (left, right) = ink(&b);
    assert!(left >= 15 && right <= 560, "{left}..{right}");
    assert!(right - left > 500);
}

#[test]
fn bad_images_and_codes_are_errors_not_crashes() {
    let image = |file: Vec<u8>| {
        [
            Block::Rule,
            Block::Image {
                file,
                max_width: 100,
                max_height: 100,
            },
        ]
    };
    let mut fonts = Fonts::cairo();
    let good = png(20, 20, |x, _| x > 5);
    for file in [
        vec![],
        b"not an image".to_vec(),
        good[..good.len() / 2].to_vec(),
        png(9000, 1, |_, _| true),
    ] {
        assert_eq!(
            render(&image(file), &Paper::mm80(), &mut fonts),
            Err(RenderError::Image { block: 1 })
        );
    }
    let long = "x".repeat(5000);
    assert_eq!(
        render(&[Block::qr(long)], &Paper::mm80(), &mut fonts),
        Err(RenderError::Qr { block: 0 })
    );
}

#[test]
fn odd_input_draws_something_sensible() {
    let wild = |size| TextStyle::new(size).indent(u16::MAX);
    let blocks = [
        Block::text("", TextStyle::default()),
        Block::text("\n\u{0}\t", TextStyle::default()),
        Block::text("a", wild(f32::NAN)),
        Block::row("ا", "b", wild(-5.0)),
        Block::boxed("كلام طويل جدا داخل إطار صغير", wild(1e9)),
    ];
    for width in [0, 64, 65, 384, u32::MAX] {
        let b = draw(&blocks, &Paper::new(width)).bitmap;
        assert!((64..=4096).contains(&b.width()));
    }
}

#[test]
fn fonts_say_what_is_wrong_with_them() {
    assert_eq!(Fonts::new([]).err(), Some(FontError::None));
    let cairo = include_bytes!("../fonts/Cairo-Regular.ttf").to_vec();
    assert_eq!(
        Fonts::new([cairo, vec![1, 2, 3]]).err(),
        Some(FontError::Unreadable(1))
    );
}

/// `TILLROLL_PROOF=<folder> cargo test --all-features proof` writes pictures.
#[test]
fn proof() {
    let Some(dir) = std::env::var_os("TILLROLL_PROOF") else {
        return;
    };
    for (name, paper) in [("rtl80", Paper::mm80().rtl()), ("ltr58", Paper::mm58())] {
        let b = draw(&receipt(), &paper).bitmap;
        let img = image::GrayImage::from_fn(b.width(), b.height(), |x, y| {
            image::Luma([if b.is_black(x, y) { 0 } else { 255 }])
        });
        img.save(std::path::Path::new(&dir).join(format!("{name}.png")))
            .unwrap();
    }
}

#[test]
fn a_text_picture_is_dark_where_the_picture_is() {
    // Black on the left, white on the right, inside a black frame.
    let file = png(200, 100, |x, y| {
        !(100..197).contains(&x) || !(3..97).contains(&y)
    });
    let b = draw(&[Block::text_picture(file)], &Paper::mm80()).bitmap;
    let ink = |x0: u32, x1: u32| {
        (60..b.height() - 60)
            .flat_map(|y| (x0..x1).map(move |x| (x, y)))
            .filter(|(x, y)| b.is_black(*x, *y))
            .count()
    };
    assert!(ink(40, 240) > 10 * ink(320, 520).max(1));
}

#[test]
fn a_text_picture_fits_every_paper_and_letter_size() {
    let tall = png(40, 400, |x, y| (x + y) % 7 < 3);
    for width in [64, 384, 576] {
        for letter in [0, 1, 2, 8, 255] {
            let block = Block::TextPicture {
                file: tall.clone(),
                letter,
                max_height: 300,
            };
            let b = draw(&[block], &Paper::new(width)).bitmap;
            let (left, right) = self::ink(&b);
            assert!(left > 0 && right < width, "{width} {letter}");
            assert!(b.height() <= 300 + 60, "{width} {letter} {}", b.height());
        }
    }
}

#[test]
fn a_picture_as_plain_text() {
    let file = png(300, 300, |x, y| x.abs_diff(150) + y.abs_diff(150) < 140);
    let text = tillroll::text_picture(&file, 40).unwrap();
    assert!(text.lines().all(|line| line.chars().count() <= 40));
    assert!((20..=26).contains(&text.lines().count()));
    assert!(text.is_ascii());
    assert_eq!(text, tillroll::text_picture(&file, 40).unwrap());
    assert_eq!(tillroll::text_picture(b"not an image", 40), None);
    // One flat tone, a single dot and a clear picture are still pictures.
    for odd in [
        png(50, 50, |_, _| true),
        png(1, 1, |_, _| true),
        png(9, 9, |_, _| false),
    ] {
        assert!(tillroll::text_picture(&odd, 8).is_some());
    }
}

#[test]
fn a_damaged_text_picture_is_an_error() {
    let drawn = render(
        &[Block::text_picture(b"not an image".to_vec())],
        &Paper::mm80(),
        &mut Fonts::cairo(),
    );
    assert_eq!(drawn.unwrap_err(), RenderError::Image { block: 0 });
}

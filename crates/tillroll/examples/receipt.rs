//! Draws the receipts in the README and saves them as pictures:
//!
//! ```bash
//! cargo run -p tillroll --all-features --example receipt -- docs/images
//! ```

use tillroll::{render, Bitmap, Block, Fonts, Paper, TextStyle};

const LINK: &str = "https://pub.dev/packages/tillroll";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let mut fonts = Fonts::cairo();

    let small = TextStyle::new(24.0);
    let normal = TextStyle::new(29.0);
    let title = TextStyle::new(48.0).bold().centered();
    let total = TextStyle::new(38.0).bold();

    let arabic = [
        Block::text("مقهى النيل", title),
        Block::text("شارع النيل، القاهرة", small.centered()),
        Block::Rule,
        Block::row("قهوة تركي × 2", "110.00", normal),
        Block::text("سكر مظبوط", small),
        Block::row("Iced Latte كبير", "85.00", normal),
        Block::row("كيكة البرتقال", "60.00", normal),
        Block::Rule,
        Block::row("الإجمالي", "255.00 ج.م", total),
        Block::Gap(12),
        Block::qr(LINK),
        Block::text("شكراً لزيارتكم", normal.centered()),
    ];
    let english = [
        Block::text("Nile Café", title),
        Block::text("Nile Street, Cairo", small.centered()),
        Block::Rule,
        Block::row("Turkish coffee × 2", "110.00", normal),
        Block::text("Medium sugar", small),
        Block::row("Iced latte, large", "85.00", normal),
        Block::row("Orange cake", "60.00", normal),
        Block::Rule,
        Block::row("Total", "EGP 255.00", total),
        Block::Gap(12),
        Block::qr(LINK),
        Block::text("Thank you", normal.centered()),
    ];
    // The one in the plugin's quick start.
    let quick = [
        Block::text("مقهى النيل", TextStyle::new(40.0).bold().centered()),
        Block::Rule,
        Block::row("قهوة تركي", "55.00", normal),
        Block::row("Iced Latte كبير", "85.00", normal),
        Block::Rule,
        Block::row("الإجمالي", "140.00 ج.م", TextStyle::new(36.0).bold()),
    ];
    let lines = [
        Block::text("مقهى النيل", TextStyle::new(56.0).bold().centered()),
        Block::Rule,
        Block::row("قهوة تركي", "55.00", TextStyle::new(38.0)),
        Block::row("كيكة البرتقال", "60.00", TextStyle::new(38.0)),
    ];

    for (name, blocks, paper) in [
        ("receipt-arabic", &arabic[..], Paper::mm80().rtl()),
        ("receipt-english", &english[..], Paper::mm80()),
        ("receipt-lines", &lines[..], Paper::mm80().rtl()),
        ("receipt-quick", &quick[..], Paper::mm80().rtl()),
    ] {
        let drawn = render(blocks, &paper, &mut fonts)?;
        assert!(
            drawn.missing.is_empty(),
            "no letter for {:?}",
            drawn.missing
        );
        save(&drawn.bitmap, &format!("{folder}/{name}.png"))?;
    }
    Ok(())
}

fn save(bitmap: &Bitmap, path: &str) -> image::ImageResult<()> {
    image::GrayImage::from_fn(bitmap.width(), bitmap.height(), |x, y| {
        image::Luma([if bitmap.is_black(x, y) { 0 } else { 255 }])
    })
    .save(path)
}

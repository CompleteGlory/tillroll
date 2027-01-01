//! Draw a picture in letters, as a receipt image and as plain text:
//! `cargo run --example text_picture -- photo.jpg out.png [letter size]`
use tillroll::{render, text_picture, Block, Fonts, Paper};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [photo, out, rest @ ..] = args.as_slice() else {
        return Err("give a photo and a PNG to write".into());
    };
    let file = std::fs::read(photo)?;
    println!("{}", text_picture(&file, 96).ok_or("not a picture")?);

    let block = Block::TextPicture {
        file,
        letter: rest.first().map_or(Ok(1), |n| n.parse())?,
        max_height: 1600,
    };
    let drawn = render(&[block], &Paper::mm80(), &mut Fonts::cairo())?.bitmap;
    image::GrayImage::from_fn(drawn.width(), drawn.height(), |x, y| {
        image::Luma([if drawn.is_black(x, y) { 0 } else { 255 }])
    })
    .save(out)?;
    Ok(())
}

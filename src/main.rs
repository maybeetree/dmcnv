use image::ImageReader;
use image::Pixel;
use image::DynamicImage;
use image::GenericImageView;

use std::ops::Div;
use std::io;
use std::io::Write;
use std::io::Seek;
use std::path::Path;

mod pdf {
    use super::*;
    use pdfium_render::prelude::*;

    // https://docs.rs/pdfium-render/latest/pdfium_render/
    
    pub fn doit(path: &impl AsRef<Path>) {
        let pdfium = Pdfium::default();

        let document = pdfium.load_pdf_from_file(path, None).unwrap();

        let render_config = PdfRenderConfig::new()
            //.set_target_width(8 * 256) // measured on paper for hex-dicht
            //.set_maximum_height(7 * 256) // same here
            .set_target_width(10 * 256)
            .set_maximum_height(8 * 256)
            // TODO check other options like rotate_if_landscape?
            ;

        for (index, page) in document.pages().iter().enumerate() {
            page.render_with_config(&render_config)
                .unwrap()
                .as_image()
                .into_rgb8()
                .save_with_format(
                    format!("out/{}.png", index),
                    image::ImageFormat::Png
                )
                .unwrap()
                ;
            break;
        }

    }
}

mod eightbit {
    use super::*;

    pub const pt_per_col: u32 = 8;
    pub const bytes_per_col: u32 = pt_per_col / 8;

    pub fn xy_to_chri(x: u32, y: u32, w: u32, h: u32) -> (u32, u32) {
        let block = y / pt_per_col;
        let byte_in_block = (y % pt_per_col) / 8;
        let bit_pos = 7 - (y % 8);

        let byte = (block * w + x) * bytes_per_col + byte_in_block;

        //eprintln!("{} {} -> {} {}", x, y, byte, bit_pos);

        return (byte, bit_pos);
    }

    pub fn doit(mode: &[u8]) {
        let img = ImageReader::open("../24x24.png")
            .unwrap()
            .decode()
            .unwrap();

        let (im_w, im_h) = img.dimensions();
        let im_h_u: u32 = im_h.div_ceil(pt_per_col) * pt_per_col;

        let mut dat: Vec<u8> = vec![0; (im_w * im_h_u / 8) as usize];

        //io::stdout().write_all(&[0x1c, 0x5a]).unwrap();
        //io::stdout().write_all(&[ 0x1b, 0x2a, 0x28 ]).unwrap();


        for (x, y, pixel) in img.pixels() {
            // TODO can luma be other than u8?
            let is_black: bool = pixel.to_luma()[0] < 128;
            let (byte, in_byte) = xy_to_chri(x, y, im_w, im_h);
            //println!("{} {} {} {}", x, y, byte, in_byte);
            dat[byte as usize] ^= (is_black as u8) << in_byte;
        }

        //io::stdout().write_all(&dat).unwrap();
        

        let chunk_size = im_w * bytes_per_col;
        let stdout = io::stdout(); // Get a handle to stdout
        let mut handle = stdout.lock(); // Lock for buffered writing

        for chunk in dat.chunks(chunk_size as usize) {

            handle.write_all(&[ 0x1b, 0x2b, 0x30 ]).unwrap();

            handle.write_all(&mode).unwrap();
            handle.write_all(&[(im_w) as u8]).unwrap();
            handle.write_all(&[0x00]).unwrap();

            handle.write_all(chunk).unwrap(); // Write each chunk
            handle.write_all(b"\r\n").unwrap(); // Write each chunk

            //handle.flush()?; // Optional: flush after each chunk if needed
        }

        //println!("{:#?}", img.dimensions());
    }
}

mod twentyfourbit {
    use super::*;

    pub const bits_per_byte: u32 = 8;
    pub const last_bit_in_byte: u32 = 7;
    pub const pt_per_col: u32 = 24;
    pub const bytes_per_col: u32 = pt_per_col / bits_per_byte;
    pub const width_multiplier: u32 = 256;

    pub fn xy_to_chri(x: u32, y: u32, w: u32, h: u32) -> (u32, u32) {
        let block = y / pt_per_col;
        let byte_in_block = (y % pt_per_col) / bits_per_byte;
        let bit_pos = last_bit_in_byte - (y % bits_per_byte);

        let byte = (block * w + x) * bytes_per_col + byte_in_block;

        //eprintln!("{} {} -> {} {}", x, y, byte, bit_pos);

        return (byte, bit_pos);
    }

    pub fn mkmatrix(img: DynamicImage) -> Vec<u8> {
        let (width_px, height_px) = img.dimensions();
        let height_px_ceil: u32 = height_px.div_ceil(pt_per_col) * pt_per_col;

        let mut dat: Vec<u8> = vec![
            0;
            (width_px * height_px_ceil / bits_per_byte) as usize
        ];

        for (x, y, pixel) in img.pixels() {
            // TODO can luma be other than u8?
            let is_black: bool = pixel.to_luma()[0] < 128;
            let (byte, in_byte) = xy_to_chri(x, y, width_px, height_px);
            dat[byte as usize] ^= (is_black as u8) << in_byte;
        }

        return dat;
    }

    pub enum Mode {
        Normal,
        Double,
        CRT,
        Triple,
        Hex,
    }

    pub fn doit(path: &str, mode: Mode) {
        let img = ImageReader::open(path)
            .unwrap()
            .decode()
            .unwrap();

        let (width_px, height_px) = img.dimensions();

        let width_units: u8 = (width_px % width_multiplier)
            .try_into().expect("Image size is too large or invalid");
        let width_blocks: u8 = (width_px / width_multiplier)
            .try_into().expect("Image size is too large or invalid");

        eprintln!("image width: {}", width_px);
        eprintln!("image height: {}", height_px);
        eprintln!("width units: {}", width_units);
        eprintln!("width blocks: {}", width_blocks);

        let chunk_size = width_px * bytes_per_col;

        let dat = mkmatrix(img);

        let stdout = io::stdout(); // Get a handle to stdout
        let mut handle = stdout.lock(); // Lock for buffered writing

        for chunk in dat.chunks(chunk_size as usize) {

            handle.write_all(&[ 0x1b, 0x2b, 0x30 ]).unwrap();
            handle.write_all(match mode {
                Mode::Normal => &[ 0x1b, 0x2a, 32 ],
                Mode::Double => &[ 0x1b, 0x2a, 33 ],
                Mode::CRT    => &[ 0x1b, 0x2a, 38 ],
                Mode::Triple => &[ 0x1b, 0x2a, 39 ],
                Mode::Hex    => &[ 0x1b, 0x2a, 40 ],
            }).unwrap();

            handle.write_all(&[ width_units, width_blocks, ]).unwrap();

            handle.write_all(chunk).unwrap(); // Write each chunk
            handle.write_all(b"\r\n").unwrap(); // Write each chunk

            handle.flush(); // Optional: flush after each chunk if needed
        }
    }
}

fn main() {
    //pdf::doit(&Path::new("../japanese.pdf"));
    pdf::doit(&Path::new("../sns.pdf"));
    //twentyfourbit::doit("out/0.png", twentyfourbit::Mode::Triple);
    twentyfourbit::doit("out/0.png", twentyfourbit::Mode::Triple);
    //twentyfourbit::doit("../256x256.png", twentyfourbit::Mode::Triple);


    // TYPE-1
    // page 109 dutch version

    // print!("Normale dichtheid\r\n");
    // eightbit::doit(&[ 0x1b, 0x4b ]);  // normale dichtheid
    // print!("\r\n");

    // print!("Dubbele dichtheid\r\n");
    // eightbit::doit(&[ 0x1b, 0x4c ]);  // dubbele dichtheid
    // print!("\r\n");

    // print!("Dubbele dichtheid; snelheid\r\n");
    // eightbit::doit(&[ 0x1b, 0x59 ]);  // dubbele dichtheid; snelheid
    // print!("\r\n");

    // print!("Vierdubbele dichtheid\r\n");
    // eightbit::doit(&[ 0x1b, 0x5a ]);  // vierdubbele dichtheid
    // print!("\r\n");

    //print!("hex-dubbele dichtheid\r\n");
    //twentyfourbit::doit(&[ 0x1c, 0x5a ]);  // hex-dichtheid
    //print!("\r\n");
    

    // TYPE-2
    // page 111 dutch version

    //print!("8bit normale dichtheid\r\n");
    //eightbit::doit(&[ 0x1b, 0x2a, 00 ]);
    //print!("\r\n");

    //print!("8bit dubbele dichtheid\r\n");
    //eightbit::doit(&[ 0x1b, 0x2a, 01 ]);
    //print!("\r\n");

    //print!("8bit dubbele dichtheid, dubbele snelheid\r\n");
    //eightbit::doit(&[ 0x1b, 0x2a, 02 ]);
    //print!("\r\n");

    //print!("8bit vierdubbele dichtheid\r\n");
    //eightbit::doit(&[ 0x1b, 0x2a, 03 ]);
    //print!("\r\n");

    //print!("8bit CRT graphics mode I\r\n");
    //eightbit::doit(&[ 0x1b, 0x2a, 04 ]);
    //print!("\r\n");

    //print!("8bit CRT graphics mode II\r\n");
    //eightbit::doit(&[ 0x1b, 0x2a, 06 ]);
    //print!("\r\n");


}

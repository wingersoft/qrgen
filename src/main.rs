use clap::Parser;
use image::Rgb;
use qrcode::QrCode;

#[derive(Parser, Debug)]
#[command(name = "qrgen")]
#[command(about = "Generate QR code images")]
struct Args {
    /// Text or URL to encode in the QR code
    #[arg(short = 't', long = "text")]
    text: String,

    /// Output file path (e.g., qr.png)
    #[arg(short = 'f', long = "file")]
    output: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // Generate QR code
    let code = QrCode::new(args.text.as_bytes())?;

    // Render QR code to image buffer
    let image = code.render::<Rgb<u8>>().build();

    // Save to file
    image.save(&args.output)?;

    println!("QR code saved to {}", args.output);

    Ok(())
}

// Remember to manually set drop for the controller so that Q1 0 and Q2 0 are sent
// on program close or object close

use anyhow::Context;
use std::io::BufRead;

fn main() -> anyhow::Result<()> {
    // Enumerate ports
    // Right side of my computer uses port /dev/cu.usbmodem2101 or /dev/tty.usbmodem2101
    let ports = serialport::available_ports().expect("No ports found!");
    for p in ports {
        println!("{}", p.port_name);
    }

    let mut port = serialport::new("/dev/cu.usbmodem2101", 115_200)
        .timeout(std::time::Duration::from_secs(1)) // Make sure board is working
        .open()
        .expect("Failed to open port");

    // Let arduino finish read
    std::thread::sleep(std::time::Duration::from_secs(2));
    port.clear(serialport::ClearBuffer::Input);

    // Make reader, get temperature
    let mut reader = std::io::BufReader::new(port.try_clone().expect("not good"));
    let mut line = String::new();

    let output = b"Q1 100\n";
    port.write_all(output)?;
    reader.read_line(&mut line)?;
    println!("Q1 100 output: {:?}", line);
    line.clear();

    for i in 0..10 {
        port.write_all(b"T1\n")
            .context("Trying to write to port to read T1")?;
        std::thread::sleep(std::time::Duration::from_secs(3));

        reader.read_line(&mut line).context("Reading temp 1")?;
        let temp: f64 = line.trim().parse()?;
        println!("Dbg output {i}: {:?}", line);
        println!(
            "Temperature 1: {temp} degrees Celsius"
        );
        line.clear();
    }

    let output = b"Q1 0\n";
    port.write(output)?;

    Ok(())
}

use portable_pty::{native_pty_system, CommandBuilder, PtySize, PtySystem};
use std::io::{self, Read, Write};

pub fn execute(cmd: CommandBuilder) -> Result<(), Box<dyn std::error::Error>> {
        let pty_system = native_pty_system();

    let pair = pty_system.openpty(PtySize {
        rows: 40,
        cols: 120,
        pixel_width: 0,
        pixel_height: 0,
    })?;

    let mut child = pair.slave.spawn_command(cmd)?;
    drop(pair.slave);

    let mut reader = pair.master.try_clone_reader()?;

    let output_thread = std::thread::spawn(move || -> io::Result<()> {
        let mut stdout = io::stdout().lock();
        let mut buffer = [0u8; 4096];

        loop {
            match reader.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => {
                    stdout.write_all(&buffer[..n])?;
                    stdout.flush()?;
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            }
        }

        Ok(())
    });

    let status = child.wait()?;

    output_thread
        .join()
        .map_err(|_| "PTY output thread panicked")??;

    println!("\nProcess exited: {status:?}");

    Ok(())
}
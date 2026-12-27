//! SIGINT raises `Interrupt` in a script that waits in a read, every time.
//!
//! One test per file: SIGINT gets the handler of the interpreter in this process.
#![cfg(not(vkrgss_interpreter_absent))]

mod common;

use std::io::{PipeReader, Read, Write, pipe};
use std::os::fd::IntoRawFd;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use vkrgss_ruby192_sys::{Interpreter, Options};

/// How often the script is interrupted. Before the patch `interrupt-flag-atomic` about one
/// signal in two hundred was lost.
const ROUNDS: usize = 800;

/// How long one interrupt may take on a loaded machine. The timer thread, which hands signals
/// on, looks every 10 ms.
const TIMEOUT: Duration = Duration::from_secs(30);

/// How long the script is in the read before the signal: longer than a turn of the timer
/// thread, which has then marked the end of a time slice. Only a thread with that mark takes
/// its flags at the moment the timer thread hands the signal on.
const SETTLE: Duration = Duration::from_millis(15);

/// Sends each byte that arrives in `ready` on, until the pipe is closed.
fn forward(mut ready: PipeReader) -> mpsc::Receiver<()> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut byte = [0];
        while ready.read_exact(&mut byte).is_ok() && sender.send(()).is_ok() {}
    });
    receiver
}

#[test]
fn every_sigint_interrupts_a_read() {
    let interpreter = Interpreter::start(Options {
        interrupt: true,
        ..Options::default()
    })
    .expect("the interpreter starts");
    // SAFETY: `pthread_self` has no preconditions.
    let ruby_thread = interpreter.run(|_| unsafe { libc::pthread_self() });

    let (ready, ready_writer) = pipe().unwrap();
    let (input, mut input_writer) = pipe().unwrap();
    let ready = forward(ready);
    let script = format!(
        "input = IO.for_fd({}); ready = IO.for_fd({}); caught = 0\n\
         {ROUNDS}.times do\n  begin\n    ready.syswrite('r'); input.gets\n  \
         rescue Interrupt\n    caught += 1\n  end\nend\nready.syswrite('r'); ready.close; caught",
        // The `IO` objects of the script close both.
        input.into_raw_fd(),
        ready_writer.into_raw_fd(),
    );

    let interrupter = thread::spawn(move || {
        // The script is ready before each read and once more after the last.
        for round in 0..=ROUNDS {
            if ready.recv_timeout(TIMEOUT).is_err() {
                // The script waits still: lines let it end, and with it the test.
                let lines = "\n".repeat(ROUNDS);
                input_writer.write_all(lines.as_bytes()).unwrap();
                return Err(format!("SIGINT {round} of {ROUNDS} was lost"));
            }
            if round == ROUNDS {
                break;
            }
            thread::sleep(SETTLE);
            // SAFETY: the interpreter thread lives until `interpreter` is dropped, after
            // this thread was joined; the interpreter has installed a handler for SIGINT.
            let sent = unsafe { libc::pthread_kill(ruby_thread, libc::SIGINT) };
            assert_eq!(sent, 0, "SIGINT is sent");
        }
        // Handed back open: a closed pipe would end the last read.
        Ok(input_writer)
    });
    let caught = interpreter.run(move |ruby| common::eval_inspect(ruby, &script));
    let input_writer = interrupter.join().unwrap().unwrap();
    assert_eq!(caught, Ok(ROUNDS.to_string()));
    drop(interpreter);
    drop(input_writer);
}

use std::io;
use std::thread;
use std::time::Duration;
fn main() {
    println!("booting up blaze ai ultra fast rust ai");
    thread::sleep(Duration::from_millis(150));
    println!("please wait");
    thread::sleep(Duration::from_millis(150));
    println!("Loading....");
    thread::sleep(Duration::from_secs(5));
    println!("Hello i am blaze ai");
    println!("A totaly working ultra efficient ai written in rust and def not codded under 5 mins by my creator\nblaze");
let mut name = String::new();
println!("Hello may i know your name before we start:-");
  io::stdin()
        .read_line(&mut name)
        .expect("Failed to read line");
        let name = name.trim();
    if name == "blaze" {
        println!("Hello blaze waht are we building today sir");
        loop {
            let mut prompt = String::new();
            io::stdin()
                .read_line(&mut prompt)
                .expect("Failed to read line");
            let prompt = prompt.trim();
            if prompt == "exit" {
                println!("bye sir");
                break;
            } else if prompt == "hack neoxes instagram like i told you to last time"{
                println!("alr i remember tht wait for a while");
                thread::sleep(Duration::from_secs(1));
                println!("thinking...");
                thread::sleep(Duration::from_secs(1));
                println!("wroking on ti");
                thread::sleep(Duration::from_millis(800));
                println!("[*] bypassing mainframe firewall on port 443...");
                for i in 0..120 {
                    println!(
                        "0x{:08x} | DUMPING PACKET {} | 4F 8A 9C 2D FF 01 E8 7B | BYPASS_NODE_{} [OK]",
                        i * 4096 + 0x7f000000u32,
                        i,
                        i % 16
                    );
                    thread::sleep(Duration::from_millis(15));
                }
                println!("[*] injecting sql quantum payload into meta database...");
                for i in 0..80 {
                    println!(
                        "[THREAD-{}] BRUTEFORCE_SHA512 :: hash=9f8a2c{:04x}e1b04d :: token_valid=FALSE",
                        i % 8,
                        i * 73
                    );
                    thread::sleep(Duration::from_millis(15));
                }
                println!("[*] extracting oauth_token & session_id from ig_auth_server...");
                for i in 0..80 {
                    println!(
                        "192.168.{}.{} -> 157.240.22.174:443 [SYN, ACK] seq={} win=65535 len=1460",
                        (i % 254) + 1,
                        (i * 3) % 254 + 1,
                        i * 1460
                    );
                    thread::sleep(Duration::from_millis(15));
                }
                println!("[*] wiping server access logs /var/log/auth.log... [DONE]");
                thread::sleep(Duration::from_secs(1));
                println!("access granted. neoxes instagram cookies dumped to local memory sir");
           
                
            } else if prompt == "thanks" {
                println!("appretiate it sir i am always there at ur service");
            }else if prompt == "bye" || prompt == "exit" || prompt == "alr bye"{
                println!("good bye sir lets work toghether or smth else later");
                break;
            } else if prompt == "shutdown" {
                println!("initiating shutdown sequence sir...");
                thread::sleep(Duration::from_millis(600));
                for i in 0..90 {
                    println!(
                        "[SHUTDOWN] KILLING PID {} | UNMOUNTING NEURAL_CORE_{} | FLUSHING RAM 0x{:08x} [OK]",
                        1000 + i * 7,
                        i % 12,
                        0x7f000000u32 - (i * 4096)
                    );
                    thread::sleep(Duration::from_millis(15));
                }
                println!("[*] wiping temporary cache & proxy traces... [DONE]");
                thread::sleep(Duration::from_millis(500));
                println!("[*] disconnecting from mainframe... [OFFLINE]");
                thread::sleep(Duration::from_secs(1));
                println!("blaze ai offline sir");
                break;
            }

            else {
                println!("thinking...");
                thread::sleep(Duration::from_secs(1));
                println!("done working on {}", prompt);
            }
        }
    } else if name.is_empty(){
        println!("I am sorry i am not aware who you are and my creator has nto allowed me to talk to strangers go away");
}
else{
    println!("Yo its nice to meet you {} dou you knwo about my creator blaze or has he finnally let me out on the internet and made me public i am tired of being in his pc", name);
}
}

use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{self, Write};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug, Clone)]
struct Person {
    id: u32,
    name: String,
    active: bool,
    scores: Vec<i32>,
}

fn sample_person() -> Person {
    Person {
        id: 42,
        name: "Alice Example".to_string(),
        active: true,
        scores: vec![10, 20, 30],
    }
}

fn write_file(path: &str, data: &[u8]) -> io::Result<()> {
    let mut f = File::create(path)?;
    use std::io::Write;
    f.write_all(data)?;
    println!("Wrote: {}", path);
    Ok(())
}

fn wait_enter() {
    println!("Press ENTER to continue...");
    let mut s = String::new();
    let _ = io::stdin().read_line(&mut s);
}

fn json_demo() {
    println!("JSON demo — using serde_json");
    let p = sample_person();
    let s = serde_json::to_string_pretty(&p).unwrap();
    println!("Serialized JSON:\n{}", s);
    let _ = write_file("examples/person.json", s.as_bytes());
    let p2: Person = serde_json::from_str(&s).unwrap();
    println!("Deserialized back: {:?}", p2);
    wait_enter();
}

fn toml_demo() {
    println!("TOML demo — using toml crate");
    let p = sample_person();
    let s = toml::to_string_pretty(&p).unwrap();
    println!("Serialized TOML:\n{}", s);
    let _ = write_file("examples/person.toml", s.as_bytes());
    let p2: Person = toml::from_str(&s).unwrap();
    println!("Deserialized back: {:?}", p2);
    wait_enter();
}

fn yaml_demo() {
    println!("YAML demo — using serde_yaml");
    let p = sample_person();
    let s = serde_yaml::to_string(&p).unwrap();
    println!("Serialized YAML:\n{}", s);
    let _ = write_file("examples/person.yaml", s.as_bytes());
    let p2: Person = serde_yaml::from_str(&s).unwrap();
    println!("Deserialized back: {:?}", p2);
    wait_enter();
}

// fn cbor_demo() {
//     println!("CBOR demo — using serde_cbor");
//     let p = sample_person();
//     let bytes = serde_cbor::to_vec(&p).unwrap();
//     println!("Serialized CBOR ({} bytes)", bytes.len());
//     let _ = write_file("examples/person.cbor", &bytes);
//     let p2: Person = serde_cbor::from_slice(&bytes).unwrap();
//     println!("Deserialized back: {:?}", p2);
//     wait_enter();
// }

// fn msgpack_demo() {
//     println!("MessagePack demo — using rmp-serde");
//     let p = sample_person();
//     let mut buf = Vec::new();
//     rmp_serde::encode::write(&mut buf, &p).unwrap();
//     println!("Serialized MessagePack ({} bytes)", buf.len());
//     let _ = write_file("examples/person.msgpack", &buf);
//     let p2: Person = rmp_serde::from_read_ref(&buf).unwrap();
//     println!("Deserialized back: {:?}", p2);
//     wait_enter();
// }

// fn bson_demo() {
//     println!("BSON demo — using bson crate");
//     let p = sample_person();
//     // BSON works via converting to Document; using serde to convert
//     let doc = bson::to_bson(&p).unwrap();
//     let bytes = match doc {
//         bson::Bson::Document(d) => bson::to_vec(&bson::Bson::Document(d)).unwrap(),
//         other => bson::to_vec(&other).unwrap(),
//     };
//     println!("Serialized BSON ({} bytes)", bytes.len());
//     let _ = write_file("examples/person.bson", &bytes);
//     let p2: Person = bson::from_slice(&bytes).unwrap();
//     println!("Deserialized back: {:?}", p2);
//     wait_enter();
// }

// fn ron_demo() {
//     println!("RON demo — using ron crate");
//     let p = sample_person();
//     let s = ron::to_string(&p).unwrap();
//     println!("Serialized RON:\n{}", s);
//     let _ = write_file("examples/person.ron", s.as_bytes());
//     let p2: Person = ron::from_str(&s).unwrap();
//     println!("Deserialized back: {:?}", p2);
//     wait_enter();
// }

// fn postcard_demo() {
//     println!("Postcard demo — compact embedded-friendly");
//     let p = sample_person();
//     let bytes = postcard::to_stdvec(&p).unwrap();
//     println!("Serialized Postcard ({} bytes)", bytes.len());
//     let _ = write_file("examples/person.postcard", &bytes);
//     let p2: Person = postcard::from_bytes(&bytes).unwrap();
//     println!("Deserialized back: {:?}", p2);
//     wait_enter();
// }

// fn bincode_demo() {
//     println!("Bincode demo — compact binary via bincode crate");
//     let p = sample_person();
//     let bytes = bincode::serialize(&p).unwrap();
//     println!("Serialized Bincode ({} bytes)", bytes.len());
//     let _ = write_file("examples/person.bin", &bytes);
//     let p2: Person = bincode::deserialize(&bytes).unwrap();
//     println!("Deserialized back: {:?}", p2);
//     wait_enter();
// }

// fn csv_demo() {
//     println!("CSV demo — tabular text via csv crate");
//     let p = sample_person();
//     let mut wtr = csv::Writer::from_writer(vec![]);
//     wtr.serialize(&p).unwrap();
//     let data = String::from_utf8(wtr.into_inner().unwrap()).unwrap();
//     println!("Serialized CSV:\n{}", data);
//     let _ = write_file("examples/person.csv", data.as_bytes());
//     let mut rdr = csv::Reader::from_reader(data.as_bytes());
//     for result in rdr.deserialize() {
//         let p2: Person = result.unwrap();
//         println!("Deserialized row: {:?}", p2);
//     }
//     wait_enter();
// }

// fn envy_demo() {
//     println!("Envy demo — deserialize from environment variables (envy crate)");
//     // For demo, set an env var and read it.
//     std::env::set_var("EWELL_ID", "7");
//     std::env::set_var("EWELL_NAME", "EnvAlice");
//     std::env::set_var("EWELL_ACTIVE", "true");
//     // Note: envy expects serde field names; using a small helper struct
//     #[derive(Deserialize, Debug)]
//     struct EnvPerson {
//         id: u32,
//         name: String,
//         active: bool,
//     }
//     match envy::prefixed("EWELL_").from_env::<EnvPerson>() {
//         Ok(ep) => println!("Deserialized from env: {:?}", ep),
//         Err(e) => println!("Failed to read env: {}", e),
//     }
//     wait_enter();
// }

// fn flexbuffers_demo() {
//     println!("FlexBuffers demo — schemaless zero-copy-ish format");
//     let p = sample_person();
//     let mut fb = flexbuffers::FlexbufferSerializer::new();
//     p.serialize(&mut fb).unwrap();
//     let bytes = fb.view();
//     println!("Serialized FlexBuffers ({} bytes)", bytes.len());
//     let _ = write_file("examples/person.flex", bytes);
//     // Reading FlexBuffers back requires interpreting the root; here we'll parse as map
//     let root = flexbuffers::Reader::get_root(bytes).to_vec();
//     println!("FlexBuffers root: {:?}", root);
//     wait_enter();
// }

// fn hjson_demo() {
//     println!("HJSON demo — human-friendly JSON (serde-supported via hjson crate)");
//     let p = sample_person();
//     let s = hjson::to_string(&p).unwrap();
//     println!("Serialized HJSON:\n{}", s);
//     let _ = write_file("examples/person.hjson", s.as_bytes());
//     let p2: Person = hjson::from_str(&s).unwrap();
//     println!("Deserialized back: {:?}", p2);
//     wait_enter();
// }

// fn pickle_demo() {
//     println!("Pickle demo — using serde_pickle (interoperable with Python's pickle formats)");
//     let p = sample_person();
//     let bytes = serde_pickle::to_vec(&p, true).unwrap(); // default: use binary pickle protocol
//     println!("Serialized Pickle ({} bytes)", bytes.len());
//     let _ = write_file("examples/person.pickle", &bytes);
//     let p2: Person = serde_pickle::from_slice(&bytes).unwrap();
//     println!("Deserialized back: {:?}", p2);
//     wait_enter();
// }

fn print_menu() {
    println!("======== Ewell: Serde Tutorial CLI ========");
    println!("Select a demo to run (enter number):");
    println!("1) JSON");
    println!("2) TOML");
    println!("3) YAML");
    println!("4) CBOR");
    println!("5) MessagePack");
    println!("6) BSON");
    println!("7) RON");
    println!("8) Postcard");
    println!("9) Bincode");
    println!("10) CSV");
    println!("11) Envy (env vars)");
    println!("12) FlexBuffers");
    println!("13) HJSON");
    println!("14) Pickle");
    println!("q) Quit");
    print!("Choice: ");
    let _ = io::stdout().flush();
}

fn ensure_examples_dir() {
    let p = std::path::Path::new("examples");
    if !p.exists() {
        std::fs::create_dir_all(p).unwrap();
    }
}

fn main() {
    ensure_examples_dir();
    loop {
        print_menu();
        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            println!("Failed to read input");
            continue;
        }
        let choice = input.trim();
        match choice {
            "1" => json_demo(),
            "2" => toml_demo(),
            "3" => yaml_demo(),
            // "4" => cbor_demo(),
            // "5" => msgpack_demo(),
            // "6" => bson_demo(),
            // "7" => ron_demo(),
            // "8" => postcard_demo(),
            // "9" => bincode_demo(),
            // "10" => csv_demo(),
            // "11" => envy_demo(),
            // "12" => flexbuffers_demo(),
            // "13" => hjson_demo(),
            // "14" => pickle_demo(),
            "q" | "Q" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Unknown choice: {}", choice),
        }
    }
}

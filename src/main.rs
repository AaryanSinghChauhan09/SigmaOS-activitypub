#![forbid(unsafe_code)]
//! sigmaos-activitypub — ActivityPub federation state CLI.
//!
//! Usage:
//!   sigmaos-activitypub [--store f] whoami
//!   sigmaos-activitypub [--store f] actor add <id> <name> <username> |
//!                        actor list | actor get <id>
//!   sigmaos-activitypub [--store f] note <content...> |
//!                        article <title> <content...> |
//!                        image <url>
//!   sigmaos-activitypub [--store f] object list | object get <id>
//!   sigmaos-activitypub [--store f] activity list
//!   sigmaos-activitypub [--store f] follow|unfollow <actor-id>
//!   sigmaos-activitypub [--store f] followers [actor-id] |
//!                        following [actor-id]
//!   sigmaos-activitypub [--store f] like|unlike <object-id> | likes <object-id>
//!   sigmaos-activitypub [--store f] stats
//!
//! Store: --store > $SIGMAOS_AP_STORE > XDG state sigmaos-activitypub/federation.json.

use activitypub::{ActivityPubManager, Actor, ObjectType, PublicKey};
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

fn store_path(args: &[String]) -> PathBuf {
    if let Some(i) = args.iter().position(|a| a == "--store") {
        if let Some(p) = args.get(i + 1) {
            return PathBuf::from(p);
        }
    }
    if let Ok(p) = std::env::var("SIGMAOS_AP_STORE") {
        return PathBuf::from(p);
    }
    let base = std::env::var("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".local/state")))
        .unwrap_or_else(|_| PathBuf::from("/tmp"));
    base.join("sigmaos-activitypub").join("federation.json")
}

fn strip_store(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut skip = false;
    for a in args {
        if skip {
            skip = false;
            continue;
        }
        if a == "--store" {
            skip = true;
            continue;
        }
        out.push(a.clone());
    }
    out
}

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-activitypub: {msg}");
    ExitCode::FAILURE
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-activitypub [--store f] whoami|actor|note|article|image|object|activity|follow|unfollow|followers|following|like|unlike|likes|stats");
    std::process::exit(2);
}

fn save(m: &ActivityPubManager, path: &std::path::Path) -> Result<(), String> {
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    m.save_to(path).map_err(|e| format!("save: {e}"))
}

fn remote_actor(id: &str, name: &str, username: &str) -> Actor {
    let base = id.trim_end_matches('/');
    Actor {
        id: id.to_string(),
        actor_type: ObjectType::Person,
        name: name.to_string(),
        preferred_username: username.to_string(),
        summary: String::new(),
        url: id.to_string(),
        manually_approves_followers: false,
        published: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
        public_key: PublicKey {
            id: format!("{base}#main-key"),
            key_type: "RsaSignature2017".into(),
            owner: id.to_string(),
            public_key_pem: String::new(),
        },
        endpoints: HashMap::new(),
        inbox: format!("{base}/inbox"),
        outbox: format!("{base}/outbox"),
        followers: format!("{base}/followers"),
        following: format!("{base}/following"),
        featured: None,
        icon: None,
        image: None,
        attachment: vec![],
    }
}

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let path = store_path(&raw);
    let args = strip_store(&raw);
    let Some(cmd) = args.first() else { usage() };
    let rest = &args[1..];

    let mut m = ActivityPubManager::new();
    if let Err(e) = m.load_from(&path) {
        return fail(format!("load {}: {e}", path.display()));
    }

    let local = m.local_actor.id.clone();
    let mut dirty = true;
    let result: Result<(), String> = match cmd.as_str() {
        "whoami" => {
            let a = &m.local_actor;
            println!("id: {}", a.id);
            println!("username: @{}", a.preferred_username);
            println!("name: {}", a.name);
            dirty = false;
            Ok(())
        }
        "actor" => match rest.first().map(String::as_str) {
            Some("add") => {
                let (Some(id), Some(name), Some(user)) = (rest.get(1), rest.get(2), rest.get(3))
                else {
                    usage()
                };
                let aid = m.add_actor(remote_actor(id, name, user));
                println!("{aid}");
                Ok(())
            }
            Some("list") => {
                for a in m.get_all_actors() {
                    println!("{}\t@{}\t{}", a.id, a.preferred_username, a.name);
                }
                dirty = false;
                Ok(())
            }
            Some("get") => {
                let Some(id) = rest.get(1) else { usage() };
                match m.get_actor(id) {
                    Some(a) => {
                        println!("id: {}", a.id);
                        println!("username: @{}", a.preferred_username);
                        println!("name: {}", a.name);
                        println!("type: {:?}", a.actor_type);
                        println!("inbox: {}", a.inbox);
                        println!("outbox: {}", a.outbox);
                        dirty = false;
                        Ok(())
                    }
                    None => Err(format!("actor '{id}' not found")),
                }
            }
            _ => usage(),
        },
        "note" => {
            if rest.is_empty() {
                usage();
            }
            let content = rest.join(" ");
            let oid = m.create_note(content, local.clone());
            let aid = m.create_activity(local.clone(), oid.clone());
            println!("{oid}\nactivity: {aid}");
            Ok(())
        }
        "article" => {
            if rest.len() < 2 {
                usage();
            }
            let title = rest[0].clone();
            let content = rest[1..].join(" ");
            let oid = m.create_article(title.clone(), content, local.clone());
            let aid = m.create_activity(local.clone(), oid.clone());
            println!("{oid}\nactivity: {aid}");
            Ok(())
        }
        "image" => {
            let Some(url) = rest.first() else { usage() };
            let oid = m.create_image(url.clone(), local.clone());
            println!("{oid}");
            Ok(())
        }
        "object" => match rest.first().map(String::as_str) {
            Some("list") => {
                for o in m.get_all_objects() {
                    println!("{}\t{:?}\t{}", o.id, o.object_type, o.attributed_to);
                }
                dirty = false;
                Ok(())
            }
            Some("get") => {
                let Some(id) = rest.get(1) else { usage() };
                match m.get_object(id) {
                    Some(o) => {
                        println!("id: {}", o.id);
                        println!("type: {:?}", o.object_type);
                        println!("actor: {}", o.attributed_to);
                        println!("url: {}", o.url);
                        println!("name: {}", o.name);
                        println!("content: {}", o.content);
                        dirty = false;
                        Ok(())
                    }
                    None => Err(format!("object '{id}' not found")),
                }
            }
            _ => usage(),
        },
        "activity" => {
            for a in m.get_all_activities() {
                println!("{}\t{:?}\tactor={}", a.id, a.activity_type, a.actor);
            }
            dirty = false;
            Ok(())
        }
        "follow" | "unfollow" => {
            let Some(target) = rest.first() else { usage() };
            let ok = if cmd == "follow" {
                m.follow(&local, target)
            } else {
                m.unfollow(&local, target)
            };
            if ok {
                let aid = if cmd == "follow" {
                    m.create_follow_activity(local.clone(), target.clone())
                } else {
                    String::new()
                };
                if aid.is_empty() {
                    println!("{cmd} {target}");
                } else {
                    println!("{cmd} {target}\nactivity: {aid}");
                }
                Ok(())
            } else {
                Err(format!("{cmd} failed for {target}"))
            }
        }
        "followers" | "following" => {
            let who = rest.first().map(String::as_str).unwrap_or(&local);
            let list = if cmd == "followers" {
                m.get_followers(who)
            } else {
                m.get_following(who)
            };
            for a in list {
                println!("{a}");
            }
            dirty = false;
            Ok(())
        }
        "like" | "unlike" | "likes" => {
            let Some(oid) = rest.first() else { usage() };
            match cmd.as_str() {
                "like" => {
                    if m.like(&local, oid) {
                        let aid = m.create_like_activity(local.clone(), oid.to_string());
                        println!("liked {oid}\nactivity: {aid}");
                        Ok(())
                    } else {
                        Err("like failed".into())
                    }
                }
                "unlike" => {
                    if m.unlike(&local, oid) {
                        println!("unliked {oid}");
                        Ok(())
                    } else {
                        Err("unlike failed".into())
                    }
                }
                _ => {
                    for a in m.get_likes(oid) {
                        println!("{a}");
                    }
                    dirty = false;
                    Ok(())
                }
            }
        }
        "stats" => {
            let s = &m.stats;
            println!("actors: {}", s.total_actors);
            println!("objects: {}", s.total_objects);
            println!("activities: {}", s.total_activities);
            println!("followers: {}", s.total_followers);
            println!("following: {}", s.total_following);
            println!("likes: {}", s.total_likes);
            dirty = false;
            Ok(())
        }
        _ => usage(),
    };

    match result {
        Ok(()) => {
            if dirty {
                if let Err(e) = save(&m, &path) {
                    return fail(e);
                }
            }
            ExitCode::SUCCESS
        }
        Err(e) => fail(e),
    }
}

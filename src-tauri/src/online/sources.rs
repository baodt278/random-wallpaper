//! Hỏi từng trang xem có ảnh nào. Mọi trang ở đây đều dùng được mà không cần khoá API.

use super::{body, fits_screen, hash, plain, readable, Entry, Item, MAX_SIZE};
use crate::{lang::tr, library::supported};
use anyhow::{bail, Context, Result};
use percent_encoding::percent_decode_str;
use serde_json::Value;
use std::{collections::HashSet, path::Path};
use url::Url;

pub enum Found {
    Links(Vec<Item>),
    /// Địa chỉ người dùng thêm trả thẳng ra một ảnh.
    Picture(Vec<u8>),
}

pub fn find(agent: &ureq::Agent, entry: &Entry) -> Result<Found> {
    let topic = entry.topic.trim();
    let get = |url: &str, query: &[(&str, &str)]| -> Result<Value> {
        let request = query.iter().fold(agent.get(url), |r, (k, v)| r.query(k, v));
        serde_json::from_slice(&body(request.call().map_err(readable)?)?).context(tr(
            "The site sent an unexpected reply",
            "Trang web trả về dữ liệu lạ",
        ))
    };
    let items = match entry.id.as_str() {
        "bing" => bing(&get(
            "https://www.bing.com/HPImageArchive.aspx",
            &[("format", "js"), ("idx", "0"), ("n", "8"), ("mkt", "en-US")],
        )?),
        "spotlight" => {
            // Mỗi lần hỏi chỉ được 4 ảnh.
            let mut all = vec![];
            for _ in 0..2 {
                all.extend(spotlight(&get(
                    "https://fd.api.iris.microsoft.com/v4/api/selection",
                    &[
                        ("placement", "88000820"),
                        ("bcnt", "4"),
                        ("country", "US"),
                        ("locale", "en-US"),
                        ("fmt", "json"),
                    ],
                )?));
            }
            all
        }
        // categories=100: chỉ ảnh chung, không anime, không ảnh người. purity=100: chỉ ảnh an toàn.
        "wallhaven" => wallhaven(&get(
            "https://wallhaven.cc/api/v1/search",
            &[
                ("categories", "100"),
                ("purity", "100"),
                ("sorting", "random"),
                ("atleast", "1920x1080"),
                ("ratios", "16x9,16x10"),
                ("q", topic),
            ],
        )?),
        "wikimedia" => {
            let search = format!(
                "incategory:\"Featured pictures on Wikimedia Commons\" filemime:image/jpeg filew:>2559 {topic}"
            );
            wikimedia(&get(
                "https://commons.wikimedia.org/w/api.php",
                &[
                    ("action", "query"),
                    ("format", "json"),
                    ("generator", "search"),
                    ("gsrnamespace", "6"),
                    ("gsrlimit", "40"),
                    ("gsrsort", "random"),
                    ("gsrsearch", &search),
                    ("prop", "imageinfo"),
                    ("iiprop", "url|size"),
                    ("iiurlwidth", "3840"),
                ],
            )?)
        }
        "unsplash" => {
            // Trang ít ảnh đủ lớn nhất trong 10 trang này vẫn còn hơn 30 ảnh.
            let page = fastrand::u32(1..=10).to_string();
            unsplash(&get(
                "https://picsum.photos/v2/list",
                &[("limit", "100"), ("page", &page)],
            )?)
        }
        "nasa" => {
            // Trang này bắt buộc có từ khoá.
            let usual = ["nebula", "galaxy", "earth from space", "aurora", "mars", "saturn"];
            let (topic, pages) = match topic {
                "" => (usual[fastrand::usize(..usual.len())], 3),
                t => (t, 1),
            };
            let page = fastrand::u32(1..=pages).to_string();
            nasa(&get(
                "https://images-api.nasa.gov/search",
                &[
                    ("q", topic),
                    ("media_type", "image"),
                    ("page_size", "100"),
                    ("page", &page),
                ],
            )?)
        }
        _ => return custom(agent, &entry.url),
    };
    let mut items = none_is_error(items)?;
    // Bing xếp theo ngày, các trang khác thì xáo để mỗi lần được ảnh khác.
    if entry.id != "bing" {
        fastrand::shuffle(&mut items);
    }
    Ok(Found::Links(items))
}

fn none_is_error(items: Vec<Item>) -> Result<Vec<Item>> {
    if items.is_empty() {
        bail!(tr(
            "No pictures found. Try another topic or address.",
            "Không tìm thấy ảnh nào. Thử chủ đề hoặc địa chỉ khác."
        ));
    }
    Ok(items)
}

/// Tên file dễ đọc từ một tiêu đề bất kỳ: chỉ giữ chữ, số, `-`, `_` và khoảng trắng.
fn title(text: &str) -> String {
    let clean: String = text
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { ' ' })
        .collect();
    let words: Vec<&str> = clean.split_whitespace().collect();
    words.join(" ").chars().take(60).collect::<String>().trim().into()
}

/// Bỏ phần `?…` và chỉ nhận địa chỉ https thuộc đúng máy chủ.
fn on_host(url: &str, hosts: &[&str]) -> Option<String> {
    let mut url = Url::parse(url).ok()?;
    url.set_query(None);
    (url.scheme() == "https" && hosts.contains(&url.host_str()?)).then(|| url.into())
}

fn array(value: &Value) -> impl DoubleEndedIterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

/// Ảnh cũ trước, mới sau, để thứ tự tải cũng là thứ tự thời gian.
fn bing(reply: &Value) -> Vec<Item> {
    array(&reply["images"])
        .rev()
        .filter_map(|i| {
            let id = i["urlbase"].as_str()?.strip_prefix("/th?id=OHR.")?;
            let date = i["startdate"].as_str().filter(|d| d.len() == 8)?;
            if !plain(id) || !date.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let name = id.split('_').next()?;
            let (y, m, d) = (&date[..4], &date[4..6], &date[6..]);
            Some(Item {
                name: format!("{y}-{m}-{d} {name}.jpg"),
                url: format!("https://www.bing.com/th?id=OHR.{id}_UHD.jpg"),
            })
        })
        .collect()
}

fn spotlight(reply: &Value) -> Vec<Item> {
    array(&reply["batchrsp"]["items"])
        .filter_map(|i| {
            // Mỗi mục lại là một chuỗi JSON.
            let ad: Value = serde_json::from_str(i["item"].as_str()?).ok()?;
            let ad = &ad["ad"];
            let url = on_host(
                ad["landscapeImage"]["asset"].as_str()?,
                &["res.public.onecdn.static.microsoft"],
            )?;
            let name = title(ad["title"].as_str().unwrap_or_default());
            Some(Item {
                name: format!("{name} {}.jpg", hash(&url)).trim().into(),
                url,
            })
        })
        .collect()
}

fn wallhaven(reply: &Value) -> Vec<Item> {
    array(&reply["data"])
        .filter_map(|i| {
            let url = on_host(i["path"].as_str()?, &["w.wallhaven.cc"])?;
            let name = url.rsplit('/').next()?;
            let ok = i["purity"] == "sfw"
                && plain(name.rsplit_once('.')?.0)
                && supported(Path::new(name))
                && i["file_size"].as_u64().is_some_and(|s| s <= MAX_SIZE);
            ok.then(|| Item {
                name: name.into(),
                url: url.clone(),
            })
        })
        .collect()
}

fn wikimedia(reply: &Value) -> Vec<Item> {
    let pages = reply["query"]["pages"].as_object();
    pages
        .into_iter()
        .flat_map(|p| p.values())
        .filter_map(|p| {
            let info = &p["imageinfo"][0];
            let url = on_host(
                info["thumburl"].as_str()?,
                &["upload.wikimedia.org", "thumb.wikimedia.org"],
            )?;
            let name = p["title"].as_str()?.trim_start_matches("File:");
            let name = title(name.rsplit_once('.').map_or(name, |n| n.0));
            let fits = fits_screen(info["width"].as_u64()?, info["height"].as_u64()?);
            fits.then(|| Item {
                name: format!("{name} {}.jpg", p["pageid"]),
                url,
            })
        })
        .collect()
}

/// Picsum là kho ảnh lấy từ Unsplash, tự cắt ảnh theo cỡ yêu cầu.
fn unsplash(reply: &Value) -> Vec<Item> {
    array(reply)
        .filter_map(|i| {
            let id = i["id"].as_str().filter(|id| plain(id))?;
            let (width, height) = (i["width"].as_u64()?, i["height"].as_u64()?);
            let author = title(i["author"].as_str().unwrap_or_default());
            (width >= 2560 && fits_screen(width, height)).then(|| Item {
                name: format!("{author} {id}.jpg").trim().into(),
                url: format!("https://picsum.photos/id/{id}/3840/2160.jpg"),
            })
        })
        .collect()
}

fn nasa(reply: &Value) -> Vec<Item> {
    array(&reply["collection"]["items"])
        .filter_map(|i| {
            let id = i["data"][0]["nasa_id"].as_str()?;
            // Bản lớn nhất vừa màn hình; ảnh không ghi kích thước thì bỏ.
            let link = array(&i["links"])
                .filter(|l| {
                    let side = |k: &str| l[k].as_u64().unwrap_or(0);
                    side("width") >= 1920 && fits_screen(side("width"), side("height"))
                })
                .filter(|l| l["href"].as_str().is_some_and(|h| h.ends_with(".jpg")))
                .max_by_key(|l| l["width"].as_u64())?;
            // Tên ảnh có dấu cách thì địa chỉ cũng có, Url mã hoá lại giúp.
            let url = on_host(link["href"].as_str()?, &["images-assets.nasa.gov"])?;
            let name = title(i["data"][0]["title"].as_str().unwrap_or_default());
            Some(Item {
                name: format!("{name} {}.jpg", hash(id)).trim().into(),
                url,
            })
        })
        .collect()
}

// ---- Nguồn người dùng tự thêm ----

/// RSS, JSON, trang web, hoặc địa chỉ trả thẳng ra ảnh.
fn custom(agent: &ureq::Agent, address: &str) -> Result<Found> {
    if !address.starts_with("https://") && !address.starts_with("http://") {
        bail!(tr(
            "The address must start with https://",
            "Địa chỉ phải bắt đầu bằng https://"
        ));
    }
    let response = agent.get(address).call().map_err(readable)?;
    let is_picture = response.content_type().starts_with("image/");
    let data = body(response)?;
    if is_picture {
        return Ok(Found::Picture(data));
    }
    let mut items = none_is_error(links(&String::from_utf8_lossy(&data)))?;
    fastrand::shuffle(&mut items);
    Ok(Found::Links(items))
}

/// Nhặt mọi địa chỉ ảnh trong một văn bản, bất kể là RSS, JSON hay HTML.
fn links(text: &str) -> Vec<Item> {
    let text = text
        .replace("\\/", "/")
        .replace("\\u0026", "&")
        .replace("&amp;", "&");
    let mut seen = HashSet::new();
    text.match_indices("http")
        .filter_map(|(start, _)| {
            let rest = &text[start..];
            let end = rest
                .find(|c: char| c.is_whitespace() || "\"'<>\\)`".contains(c))
                .unwrap_or(rest.len());
            let url = Url::parse(&rest[..end]).ok()?;
            if !matches!(url.scheme(), "http" | "https") || !seen.insert(url.to_string()) {
                return None;
            }
            let path = percent_decode_str(url.path()).decode_utf8_lossy().into_owned();
            let file = path.rsplit('/').next().unwrap_or_default();
            // Vài trang như images.unsplash.com ghi định dạng ở phần sau dấu hỏi.
            let by_query = url
                .query_pairs()
                .any(|(k, v)| (k == "fm" || k == "format") && matches!(&*v, "jpg" | "jpeg" | "png"));
            let (stem, extension) = match file.rsplit_once('.') {
                Some((stem, e)) if supported(Path::new(file)) => (stem, e.to_ascii_lowercase()),
                _ if by_query => (file, "jpg".into()),
                _ => return None,
            };
            Some(Item {
                name: format!("{} {}.{extension}", title(stem), hash(url.as_str()))
                    .trim()
                    .into(),
                url: url.into(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_bing_and_rejects_strange_names() {
        let image = |base: &str, date: &str| json!({ "urlbase": base, "startdate": date });
        let reply = json!({ "images": [
            image("/th?id=OHR.SantaStockings_EN-US637", "20261224"),
            image("/th?id=OHR.Hamnoy_EN-US317", "20261220"),
            image("/th?id=OHR.../../evil", "20261220"),
            image("https://evil.example/x", "20261220"),
            image("/th?id=OHR.Bad_EN-US1", "../../.."),
        ]});
        let items = bing(&reply);
        let names: Vec<_> = items.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, ["2026-12-20 Hamnoy.jpg", "2026-12-24 SantaStockings.jpg"]);
        assert_eq!(items[0].url, "https://www.bing.com/th?id=OHR.Hamnoy_EN-US317_UHD.jpg");
        assert!(bing(&json!({})).is_empty());
    }

    #[test]
    fn reads_wallhaven_and_rejects_unsafe_items() {
        let image = |path: &str, purity: &str, size: u64| json!({ "path": path, "purity": purity, "file_size": size });
        let good = "https://w.wallhaven.cc/full/4l/wallhaven-4lwpxy.jpg";
        let reply = json!({ "data": [
            image(good, "sfw", 1000),
            image(good, "sketchy", 1000),
            image(good, "sfw", MAX_SIZE + 1),
            image("https://evil.example/full/4l/a.jpg", "sfw", 1000),
            image("https://w.wallhaven.cc/full/4l/..%2F..%2Fa.jpg", "sfw", 1000),
            image("https://w.wallhaven.cc/full/4l/a.exe", "sfw", 1000),
        ]});
        let expected = Item { name: "wallhaven-4lwpxy.jpg".into(), url: good.into() };
        assert_eq!(wallhaven(&reply), [expected]);
    }

    #[test]
    fn reads_the_other_sites() {
        let ad = |asset: &str| json!({ "item": json!({ "ad": { "title": "'Who' you/laughing?", "landscapeImage": { "asset": asset } } }).to_string() });
        let reply = json!({ "batchrsp": { "items": [
            ad("https://res.public.onecdn.static.microsoft/a/b_3840x2160.jpg"),
            ad("https://evil.example/b.jpg"),
        ]}});
        let items = spotlight(&reply);
        assert_eq!(items.len(), 1);
        assert!(items[0].name.starts_with("Who you laughing "), "{}", items[0].name);

        let page = |id: u32, w: u32, h: u32| json!({ "pageid": id, "title": "File:Núi & biển.jpg", "imageinfo": [{ "width": w, "height": h, "thumburl": "https://thumb.wikimedia.org/a.jpg?utm_source=x" }] });
        let reply = json!({ "query": { "pages": { "1": page(1, 6000, 4000), "2": page(2, 4000, 6000) } } });
        let expected = Item { name: "Núi biển 1.jpg".into(), url: "https://thumb.wikimedia.org/a.jpg".into() };
        assert_eq!(wikimedia(&reply), [expected]);

        let reply = json!([{ "id": "61", "author": "Alex", "width": 3264, "height": 2448 }, { "id": "../x", "width": 4000, "height": 2500 }]);
        assert_eq!(unsplash(&reply)[0].url, "https://picsum.photos/id/61/3840/2160.jpg");
        assert_eq!(unsplash(&reply).len(), 1);

        let link = |name: &str, w: u32, h: u32| json!({ "href": format!("https://images-assets.nasa.gov/image/{name}"), "width": w, "height": h });
        let item = |links: Value| json!({ "data": [{ "nasa_id": "P 1", "title": "Ring" }], "links": links });
        let reply = json!({ "collection": { "items": [
            item(json!([link("P 1/a~medium.jpg", 1280, 640), link("P 1/a~orig.jpg", 2800, 1400)])),
            item(json!([link("b~orig.jpg", 900, 700)])),
        ]}});
        let items = nasa(&reply);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].url, "https://images-assets.nasa.gov/image/P%201/a~orig.jpg");
    }

    #[test]
    fn finds_picture_links_in_any_text() {
        let text = r#"
            <enclosure url="https://a.example/x/Big%20Sky.JPG?w=1&amp;h=2" type="image/jpeg"/>
            <img src='https://a.example/x/Big%20Sky.JPG?w=1&h=2'> <a href="https://a.example/page.html">
            {"u":"https:\/\/b.example\/p.png","v":"https://images.unsplash.com/photo-1?fm=jpg\u0026w=3000"}
            ![](http://c.example/..%2F..%2Fetc.jpg) ftp://d.example/no.jpg httpfoo.jpg"#;
        let items = links(text);
        let urls: Vec<_> = items.iter().map(|i| i.url.as_str()).collect();
        assert_eq!(urls, [
            "https://a.example/x/Big%20Sky.JPG?w=1&h=2",
            "https://b.example/p.png",
            "https://images.unsplash.com/photo-1?fm=jpg&w=3000",
            "http://c.example/..%2F..%2Fetc.jpg",
        ]);
        assert!(items[0].name.starts_with("Big Sky ") && items[0].name.ends_with(".jpg"));
        assert!(items.iter().all(|i| !i.name.contains(['/', '\\', ':'])));
    }
}

//! Native file pickers and project session transitions for the Tauri host.
use super::{checking, parse, Session, Studio};
use serde_json::{json, Value};
use std::path::PathBuf;
use watermark_studio::{
    editor::Editor,
    encoding::Settings,
    media::{self, Res},
    project::{self, Project, EXTENSION},
};

pub fn example() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let mut root = exe.parent()?;
    // Cargo keeps the binary under target/{debug,release} during development.
    if let Some(target) = root
        .parent()
        .filter(|p| p.file_name().is_some_and(|n| n == "target"))
    {
        if let Some(repo) = target.parent().filter(|p| p.join("Cargo.toml").is_file()) {
            root = repo;
        }
    }
    let path = root.join("examples/motion-demo.wmstudio");
    (path.is_file() && path.with_extension("mp4").is_file()).then_some(path)
}

fn project_dialog(en: bool) -> rfd::FileDialog {
    rfd::FileDialog::new().add_filter(
        if en {
            "Watermark Studio project"
        } else {
            "净影工程"
        },
        &[EXTENSION],
    )
}
pub fn pick(en: bool) -> Value {
    json!(project_dialog(en).pick_file())
}

pub fn open(st: &Studio, a: &Value) -> Res<Value> {
    st.stop();
    let path: PathBuf = parse(&a["path"])?;
    if path.is_dir() {
        return Ok(json!({"folder":true}));
    }
    let mut editor = Editor::default();
    let mut settings = None;
    let mut time = 0.;
    let mut project_path = None;
    let mut relinked = false;
    let video = if project::is_project(&path) {
        let project = Project::read(&path)?;
        let source = match project.locate(&path) {
            Some(source) => source,
            None => {
                if checking() {
                    return Err("找不到工程源视频".into());
                }
                let name = project
                    .source
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy();
                let title = if a["en"] == true {
                    format!("Locate missing source video · {name}")
                } else {
                    format!("请重新定位工程源视频 · {name}")
                };
                let Some(chosen) = rfd::FileDialog::new().set_title(title).pick_file() else {
                    return Ok(Value::Null);
                };
                chosen
            }
        };
        relinked = source != project.source;
        let v = project.open_source(source)?;
        time = project.time.min(v.last());
        editor.doc = project.doc;
        settings = Some(project.settings);
        // Opening the bundled demo creates an untitled copy. Save prompts for a destination.
        if example().as_ref() != Some(&path) {
            project_path = Some(path);
        }
        v
    } else {
        let v = media::inspect(path)?;
        if a["template"] == true {
            let q = st.queue.lock().unwrap();
            if let Some(t) = &q.data.config.template {
                editor.doc.layers = t.adapt(&v, q.data.config.relative)?;
                editor.doc.selected = Some(0);
            }
        }
        v
    };
    let mut s = st.session.lock().unwrap();
    *s = Session {
        video: Some(video),
        revision: s.revision + 1,
        saved: editor.doc.layers.clone(),
        project_path,
        saved_settings: settings.clone(),
        relinked,
        editor,
        ..Default::default()
    };
    let mut out = s.snapshot();
    out["settings"] = json!(settings);
    out["time"] = json!(time);
    Ok(out)
}

pub fn save(st: &Studio, a: &Value) -> Res<Value> {
    let settings: Settings = parse(&a["settings"])?;
    let (project, rev, prior) = {
        let s = st.session.lock().unwrap();
        (
            Project::capture(s.current()?, &s.editor.doc, parse(&a["time"])?, settings)?,
            s.revision,
            s.project_path.clone(),
        )
    };
    let path = if let Some(existing) = prior.filter(|_| a["saveAs"] != true) {
        existing
    } else if checking() {
        // ui-check is never permitted to choose an arbitrary save destination.
        std::env::current_dir()
            .map_err(|e| e.to_string())?
            .join("checks/roundtrip.wmstudio")
    } else {
        let stem = project
            .source
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy();
        let mut dialog =
            project_dialog(a["en"] == true).set_file_name(format!("{stem}.{EXTENSION}"));
        if let Some(p) = project.source.parent() {
            dialog = dialog.set_directory(p);
        }
        let Some(mut path) = dialog.save_file() else {
            return Ok(Value::Null);
        };
        if path.extension().is_none() {
            path.set_extension(EXTENSION);
            if path.exists() {
                return Err("文件已存在，请换一个文件名，以免覆盖原文件".into());
            }
        }
        path
    };
    project.write(&path)?;
    let mut s = st.session.lock().unwrap();
    if s.revision != rev {
        return Err("工程已保存，后续编辑尚未保存".into());
    }
    s.project_path = Some(path);
    s.saved = project.doc.layers;
    s.saved_settings = Some(project.settings);
    s.options_changed = false;
    s.relinked = false;
    Ok(s.snapshot())
}

//! Author-owned baked models. Imported once; native meshes/animation run in-game.
use std::{path::{Path,PathBuf},collections::HashMap};

pub(crate) fn segments(key:&str)->Option<(&str,&str)>{
    let (owner,asset)=key.strip_prefix("mod:")?.split_once('/')?;
    let valid=|s:&str|!s.is_empty()&&s.len()<=64&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'-'||b==b'_');
    (valid(owner)&&valid(asset)).then_some((owner,asset))
}
pub(crate) fn valid_seg(s:&str)->bool{
    !s.is_empty()&&s.len()<=64&&s.chars().any(|c|c!='.')&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b"._-".contains(&b))
}
/// Validate a `mod:<owner>/<rel>.png` sprite/icon key.
pub(crate) fn sprite_key_ok(key:&str)->bool{
    let Some((owner,rel))=key.strip_prefix("mod:").and_then(|s|s.split_once('/')) else{return false;};
    if !segments(&format!("mod:{owner}/ok")).is_some()||rel.is_empty()||rel.len()>128||rel.starts_with('/'){return false;}
    rel.split('/').all(valid_seg)
}
/// "as:<folder>": one of the game's own exported models by its folder under `models` ("SkyWarden/tiers/SkyWarden050",
/// "map_editor/CritterPigeon"): what an imported BTD6 mod shows something else as (official_mods.py model_folders).
pub(crate) fn borrowed(key:&str)->Option<&str>{
    key.strip_prefix("as:").filter(|rel|rel.len()<=160&&(2..=3).contains(&rel.split('/').count())&&rel.split('/').all(borrowed_seg))
}
fn borrowed_seg(s:&str)->bool{
    !s.is_empty()&&s.chars().any(|c|c!='.')&&s.chars().all(|c|c.is_ascii_alphanumeric()||"._-+() ".contains(c))
}
pub(crate) fn model(root:&Path,key:&str)->PathBuf{
    if let Some(rel)=borrowed(key){return root.join("models").join(rel);}
    if key.starts_with("as:"){return root.join("models/__invalid_mod_asset");}
    if let Some((owner,asset))=segments(key){return crate::modding::directory(root).join(owner).join("assets").join(asset);}
    if key.starts_with("mod:"){return root.join("models/__invalid_mod_asset");}
    root.join("models").join(key)
}
/// The particle effect a BTD6 mod's shot is drawn as: a prefab with nothing else ("as:effects/<name>"), or a map prop's own
/// (the Fire Pit's flames over its logs).
pub fn effect(key:&str)->Option<&str>{
    let rel=borrowed(key)?;
    rel.strip_prefix("effects/").or_else(||rel.strip_prefix("map_editor/").filter(|n|n.starts_with("Fx")||n.starts_with("FX")||n.starts_with("AmbientFx")))
}
/// A key that names its whole folder (a mod's asset or a borrowed model), not one inside its tower's or kind's.
fn own(key:&str)->bool{key.starts_with("mod:")||key.starts_with("as:")}
static EFFECT_BODY:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
/// Some tower or bloon has been asked for whose look is only an effect.
pub(crate) fn any_effect_body()->bool{EFFECT_BODY.load(std::sync::atomic::Ordering::Relaxed)}
/// The model folder of a borrowed tower or bloon look: an effect or a prop with one plays its own, and a look that is
/// nothing else has the game's empty model for a body.
pub(crate) fn body(root:&Path,key:&str)->PathBuf{
    if effect(key).is_some(){EFFECT_BODY.store(true,std::sync::atomic::Ordering::Relaxed);}
    if key.starts_with("as:effects/")&&borrowed(key).is_some(){return root.join("models/projectiles/Empty");}
    model(root,key)
}
pub(crate) fn tier(root:&Path,base:&str,key:&str)->PathBuf{
    if own(key){body(root,key)}else{model(root,base).join("tiers").join(key)}
}
pub(crate) fn projectile(root:&Path,key:&str)->PathBuf{
    if own(key){model(root,key)}else{root.join("models/projectiles").join(key)}
}
pub(crate) fn extra(root:&Path,key:&str)->PathBuf{
    if key.starts_with("mod:"){model(root,key)}else{root.join("models").join("extra").join(key)}
}
/// Index names only at load/reload. Meshes and PNGs retain the normal lazy caches.
pub(crate) fn register<S:std::hash::BuildHasher>(root:&Path,index:&mut HashMap<String,String,S>){
    index.retain(|k,_|!own(k));
    borrow_models(root,index);
    for owner in std::fs::read_dir(crate::modding::directory(root)).into_iter().flatten().flatten().take(256){
        for asset in std::fs::read_dir(owner.path().join("assets")).into_iter().flatten().flatten().take(256){
            let key=format!("mod:{}/{}",owner.file_name().to_string_lossy(),asset.file_name().to_string_lossy());
            if segments(&key).is_some()&&asset.path().join("meta.json").is_file(){index.insert(key.clone(),key);}
        }
    }
}
/// The game's models a mod's shot may be shown as, indexed by their own key; only with a mod installed.
fn borrow_models<S:std::hash::BuildHasher>(root:&Path,index:&mut HashMap<String,String,S>){
    if std::fs::read_dir(crate::modding::directory(root)).into_iter().flatten().flatten().next().is_none(){return;}
    let models=root.join("models");
    let mut groups:Vec<String>=["props","pets","air","bosses","bloons","subtowers","extra","fans","map_editor"].map(String::from).to_vec();
    groups.extend(std::fs::read_dir(&models).into_iter().flatten().flatten().map(|d|format!("{}/tiers",d.file_name().to_string_lossy())));
    for group in groups{
        for d in std::fs::read_dir(models.join(&group)).into_iter().flatten().flatten(){
            let key=format!("as:{group}/{}",d.file_name().to_string_lossy());
            if borrowed(&key).is_some(){index.insert(key.clone(),key);}
        }
    }
}
/// Index mod PNG icons/portraits under `mods/<owner>/assets/` as `mod:<owner>/<rel>` (with and without `.png`).
pub(crate) fn register_sprites(root:&Path,index:&mut HashMap<String,(PathBuf,[f32;4],f32)>){
    index.retain(|k,_|!k.starts_with("mod:"));
    fn walk(dir:&Path,rel_prefix:&str,owner:&str,depth:u8,out:&mut HashMap<String,(PathBuf,[f32;4],f32)>){
        if depth>3{return;}
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten().take(256){
            let name=entry.file_name().to_string_lossy().into_owned();
            if !valid_seg(&name){continue;}
            let rel=if rel_prefix.is_empty(){name.clone()}else{format!("{rel_prefix}/{name}")};
            if entry.file_type().is_ok_and(|t|t.is_dir()){
                walk(&entry.path(),&rel,owner,depth+1,out);
            }else if let Some(stem)=name.strip_suffix(".png"){
                let full=format!("mod:{owner}/{rel}");
                let no_ext=format!("mod:{owner}/{}",if rel_prefix.is_empty(){stem.to_owned()}else{format!("{rel_prefix}/{stem}")});
                out.insert(full,(entry.path(),[0.0;4],10.8));
                out.insert(no_ext,(entry.path(),[0.0;4],10.8));
            }
        }
    }
    for owner in std::fs::read_dir(crate::modding::directory(root)).into_iter().flatten().flatten().take(256){
        let oname=owner.file_name().to_string_lossy().into_owned();
        if segments(&format!("mod:{oname}/ok")).is_some(){
            walk(&owner.path().join("assets"),"",&oname,0,index);
        }
    }
}
#[cfg(test)]mod tests{
    #[test]fn borrowed_models_stay_inside_the_models_folder(){
        let root=super::Path::new("R");
        let at=|k:&str|super::tier(root,"Quincy",k).to_string_lossy().replace('\\',"/");
        assert_eq!(at("as:SkyWarden/tiers/SkyWarden050"),"R/models/SkyWarden/tiers/SkyWarden050");
        assert_eq!(at("as:map_editor/CritterPigeon"),"R/models/map_editor/CritterPigeon");
        for (k,e) in [("as:effects/SoulbindMarker",Some("SoulbindMarker")),("as:map_editor/FXFirePit",Some("FXFirePit")),("as:map_editor/CritterPigeon",None),("0123",None)]{assert_eq!(effect(k),e,"{k}");}
        assert_eq!(at("QuincyLevel10"),"R/models/Quincy/tiers/QuincyLevel10");
        assert_eq!(super::tier(std::path::Path::new("R"),"SniperMonkey","as:effects/GraveGhost"),std::path::Path::new("R/models/projectiles/Empty"));
        assert!(super::any_effect_body());
        for bad in ["as:../x","as:a/../b","as:a","as:a/b/c/d","as:a//b","as:C:/x","as:a\\b/c"]{assert_eq!(at(bad),"R/models/__invalid_mod_asset","{bad}");}
    }
    use super::*;
    #[test]fn model_references_cannot_escape_the_author_assets_folder(){
        for bad in ["mod:../bad","mod:x/../../secret","mod:C:/bad","mod:x/a/b","mod:x/..","mod:/x"]{assert!(segments(bad).is_none());}
        assert_eq!(segments("mod:example/robot"),Some(("example","robot")));
        assert_eq!(model(Path::new("game/local_extracted"),"mod:example/robot"),Path::new("game/mods/example/assets/robot"));
        assert!(sprite_key_ok("mod:example/icons/base.png"));
        assert!(!sprite_key_ok("mod:example/../escape.png"));
    }
}

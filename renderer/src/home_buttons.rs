//! Our round home-menu buttons at the bottom right (DEVIATIONS.md "Main menu"): Bosses (the game's
//! Boss Challenge, always) and Mods (the Mod Manager, with Show Mods Button). Each is a copy of
//! the Settings button with round home-button art, the Knowledge caption's font and the authored
//! hover / press and rise-in clips; no images are decoded per frame.
use crate::uitree::Node;
use macroquad::prelude::*;

const MAIN:&str="MainMenuCanvas/MainMenu";
/// The blueprint-and-pen EditChallengeIcon (58.0 dropped CreateChallengeIcon from MainMenuUiAtlas).
pub(super) const MODS_SPRITE:&str="MainMenuUiAtlas/EditChallengeIcon";
/// The buttons' size and their distance from the screen's right and bottom edges.
const SIZE:f32=315.0;
const RIGHT:f32=-60.0;
const BOTTOM:f32=75.0;
/// One button's height with its caption: the next one sits this much higher.
const STEP:f32=390.0;

/// Adds the button `name` once, the `slot`-th from the bottom right (0 at the bottom).
pub(super) fn add(node:&mut Node,runtime:&mut serde_json::Value,name:&str,sprite:&str,caption:&str,slot:usize){
    if node.find(&format!("{MAIN}/{name}")).is_some(){return;}
    let Some(mut button)=node.find(&format!("{MAIN}/Settings")).cloned() else{return;};
    button.name=name.into();button.set_active("Flag",false);button.set_active("NewTowerDot",false);
    let y=BOTTOM+STEP*slot as f32;
    button.rt.amin=vec2(1.0,0.0);button.rt.amax=button.rt.amin;button.rt.pivot=vec2(1.0,0.0);
    button.rt.pos=vec2(RIGHT,y);button.rt.size=vec2(SIZE,SIZE);
    let button_size=button.rt.size;
    if let Some(image)=button.find_mut("Button"){
        image.rt.amin=vec2(0.5,0.5);image.rt.amax=image.rt.amin;image.rt.pivot=vec2(0.5,0.5);
        image.rt.pos=Vec2::ZERO;image.rt.size=button_size;
    }
    button.set_sprite("Button",Some(sprite));
    // The same outlined title font and material as the other home captions.
    if let Some(mut label)=node.find(&format!("{MAIN}/BottomButtonGroup/Knowledge/KnowledgeAnim/Button/Text")).cloned(){
        label.name="Text".into();label.active=true;
        label.rt.amin=vec2(0.5,0.0);label.rt.amax=label.rt.amin;label.rt.pivot=vec2(0.5,0.5);
        // The native 90-unit font, 200-unit text box, bottom alignment and character spacing, on
        // Knowledge's baseline.
        label.rt.pos=vec2(0.0,52.5);label.rt.size=vec2(360.0,200.0);
        label.rt.scale=node.find(&format!("{MAIN}/BottomButtonGroup")).map(|n|n.rt.scale).unwrap_or(Vec2::ONE);
        if let Some(text)=&mut label.txt{text.text=caption.to_uppercase();}
        if let Some(image)=button.find_mut("Button"){image.children.push(label);}
    }
    button.active=false;
    if let Some(main)=node.find_mut(MAIN){main.children.push(button);}
    // The authored hover / press clips, bindings aliased once at load.
    let Some(animators)=runtime["animators"].as_array_mut() else{return};
    let from=format!("{MAIN}/Settings/Button");let to=format!("{MAIN}/{name}/Button");
    let copies:Vec<_>=animators.iter().filter(|a|a["path"].as_str()==Some(from.as_str())).cloned().map(|mut a|{
        a["path"]=serde_json::json!(to);
        for clip in a["clips"].as_array_mut().into_iter().flatten(){
            for binding in clip["bindings"].as_array_mut().into_iter().flatten(){
                if let Some(path)=binding["path"].as_str().filter(|p|p.starts_with(&from)){
                    binding["path"]=serde_json::json!(format!("{to}{}",&path[from.len()..]));
                }
            }
        }
        a
    }).collect();animators.extend(copies);
    // The rise-in: Knowledge's authored bounce, offset to this resting height (timing and tangents
    // kept).
    for animator in animators.iter_mut().filter(|a|a["controller"]=="HomeScreen") {
        for clip in animator["clips"].as_array_mut().into_iter().flatten(){
            let copies:Vec<_>=clip["bindings"].as_array().into_iter().flatten()
                .filter(|b|b["path"]==format!("{MAIN}/BottomButtonGroup/Knowledge/KnowledgeAnim") && b["property"]=="m_AnchoredPosition.y")
                .cloned().map(|mut b|{
                    b["path"]=serde_json::json!(format!("{MAIN}/{name}"));
                    for key in ["start","end"] {for v in b[key].as_array_mut().into_iter().flatten(){if let Some(x)=v.as_f64(){*v=serde_json::json!(x+y as f64);}}}
                    for curve in b["curves"].as_array_mut().into_iter().flatten(){for key in curve.as_array_mut().into_iter().flatten(){if let Some(x)=key[4].as_f64(){key[4]=serde_json::json!(x+y as f64);}}}
                    b
                }).collect();
            if let Some(bindings)=clip["bindings"].as_array_mut(){bindings.extend(copies);}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn mods_sits_in_the_bottom_right_corner_and_a_second_button_above_it(){
        let mut node=Node::from_json(&json!({"name":"Scene","active":true,"children":[{"name":"MainMenuCanvas","active":true,"children":[
            {"name":"MainMenu","active":true,"children":[{"name":"Settings","active":true,"children":[
                {"name":"Button","active":true,"comps":[{"type":"Image","enabled":true,"sprite":"OptionsBtn"}]}]}]}]}]}));
        add(&mut node,&mut json!({"animators":[]}),"Mods",MODS_SPRITE,"Mods",0);
        add(&mut node,&mut json!({"animators":[]}),"Other","OptionsBtn","Other",1);
        let mods=node.find("MainMenuCanvas/MainMenu/Mods").unwrap();
        assert_eq!(mods.rt.amin,vec2(1.0,0.0));assert_eq!(mods.rt.pivot,vec2(1.0,0.0));
        assert_eq!(mods.rt.pos,vec2(-60.0,75.0));assert_eq!(mods.rt.size,vec2(315.0,315.0));
        let image=mods.find("Button").unwrap();assert_eq!(image.rt.size,mods.rt.size);
        assert_eq!(image.img.as_ref().unwrap().sprite.as_deref(),Some(MODS_SPRITE));
        assert_eq!(node.find("MainMenuCanvas/MainMenu/Other").unwrap().rt.pos,vec2(-60.0,75.0+STEP));
    }
}

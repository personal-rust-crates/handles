use crate::valid_key::ValidKey;
use crate::{handles::Handles, mesh_type::MeshType};
use bevy::pbr::StandardMaterial;
use bevy::sprite_render::ColorMaterial;
use bevy::{
    app::{Plugin, PreStartup},
    ecs::system::ResMut,
};
use bevy::{asset::Assets, color::Color, mesh::Mesh};
use config::ConfigTag;
use config::config_tag::ConfigTag;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(ConfigTag, Serialize, Deserialize, Clone)]
#[serde(
    bound = "ColorKey: ValidKey, MeshKey: ValidKey, StandardMaterialKey: ValidKey, ColorMaterialKey: ValidKey"
)]
pub struct HandlesPlugin<ColorKey, MeshKey, StandardMaterialKey, ColorMaterialKey>
where
    ColorKey: ValidKey,
    MeshKey: ValidKey,
    StandardMaterialKey: ValidKey,
{
    pub(crate) colors: HashMap<ColorKey, Color>,
    pub(crate) meshes: HashMap<MeshKey, MeshType>,
    pub(crate) standard_materials: HashMap<StandardMaterialKey, ColorKey>,
    pub(crate) color_materials: HashMap<ColorMaterialKey, ColorKey>,
}
impl<ColorKey, MeshKey, StandardMaterialKey, ColorMaterialKey>
    HandlesPlugin<ColorKey, MeshKey, StandardMaterialKey, ColorMaterialKey>
where
    ColorKey: ValidKey,
    MeshKey: ValidKey,
    StandardMaterialKey: ValidKey,
    ColorMaterialKey: ValidKey,
{
    pub fn new(
        colors: HashMap<ColorKey, Color>,
        meshes: HashMap<MeshKey, MeshType>,
        standard_materials: HashMap<StandardMaterialKey, ColorKey>,
        color_materials: HashMap<ColorMaterialKey, ColorKey>,
    ) -> Self {
        Self {
            colors,
            meshes,
            standard_materials,
            color_materials,
        }
    }

    fn init_handles(
        config: Self,
        mut handle: ResMut<Handles<MeshKey, StandardMaterialKey, ColorMaterialKey>>,
        mut meshes_asset: ResMut<Assets<Mesh>>,
        mut standard_materials_asset: ResMut<Assets<StandardMaterial>>,
        mut color_materials_asset: ResMut<Assets<ColorMaterial>>,
    ) {
        handle.with_meshes(&mut meshes_asset, config.meshes);
        handle.with_standard_materials(
            &mut standard_materials_asset,
            &config.colors,
            config.standard_materials,
        );
        handle.with_color_materials(
            &mut color_materials_asset,
            &config.colors,
            config.color_materials,
        );
    }
}
impl<ColorKey, MeshKey, StandardMaterialKey, ColorMaterialKey> Plugin
    for HandlesPlugin<ColorKey, MeshKey, StandardMaterialKey, ColorMaterialKey>
where
    ColorKey: ValidKey,
    MeshKey: ValidKey,
    StandardMaterialKey: ValidKey,
    ColorMaterialKey: ValidKey,
{
    fn build(&self, app: &mut bevy::app::App) {
        let me = self.clone();
        app.init_resource::<Assets<Mesh>>();
        app.init_resource::<Assets<StandardMaterial>>();
        app.init_resource::<Assets<ColorMaterial>>();

        app.init_resource::<Handles<MeshKey, StandardMaterialKey, ColorMaterialKey>>()
            .add_systems(
                PreStartup,
                move |handle: ResMut<Handles<MeshKey, StandardMaterialKey, ColorMaterialKey>>,
                      meshes_asset: ResMut<Assets<Mesh>>,
                      standard_materials_asset: ResMut<Assets<StandardMaterial>>,
                      color_materials_asset: ResMut<Assets<ColorMaterial>>| {
                    Self::init_handles(
                        me.clone(),
                        handle,
                        meshes_asset,
                        standard_materials_asset,
                        color_materials_asset,
                    )
                },
            );
    }
}

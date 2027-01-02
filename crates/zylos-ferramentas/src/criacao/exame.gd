# Abre todos os roteiros e cenas do projeto, também os que o jogo ainda não usou, e olha a
# câmera e a luz da cena principal. Os erros o próprio Godot escreve, com arquivo e linha.
#
# Adaptado de check_scripts_compile.gd e check_3d_scene.gd, de
# gamedev-skills/awesome-gamedev-agent-skills (Apache-2.0).
extends SceneTree


func _initialize() -> void:
	_abrir("res://")
	change_scene_to_file(ProjectSettings.get_setting("application/run/main_scene", ""))
	for i in 10:
		await physics_frame
	if current_scene != null:
		_olhar_3d()
	quit()


func _abrir(pasta: String) -> void:
	if FileAccess.file_exists(pasta.path_join(".gdignore")):
		return
	for arquivo in DirAccess.get_files_at(pasta):
		if arquivo.get_extension() in ["gd", "tscn", "tres"]:
			load(pasta.path_join(arquivo))
	for dentro in DirAccess.get_directories_at(pasta):
		if not dentro.begins_with(".") and dentro != "addons":
			_abrir(pasta.path_join(dentro))


func _olhar_3d() -> void:
	var malhas := current_scene.find_children("*", "MeshInstance3D", true, false).filter(
			func(m: MeshInstance3D) -> bool: return m.is_visible_in_tree() and m.mesh != null)
	if malhas.is_empty():
		return
	var camera := root.get_camera_3d()
	if camera == null:
		print("ZYLOS_AVISO a cena 3D não tem câmera ligada: a tela sai lisa.")
	elif malhas.all(func(m: MeshInstance3D) -> bool:
			var caixa := m.global_transform * m.get_aabb()
			return range(8).all(func(i: int) -> bool:
				return camera.is_position_behind(caixa.get_endpoint(i)))):
		print("ZYLOS_AVISO todos os objetos 3D estão atrás da câmera.")
	var luzes := current_scene.find_children("*", "Light3D", true, false).filter(
			func(l: Light3D) -> bool: return l.is_visible_in_tree() and l.light_energy > 0.0)
	if luzes.is_empty() and not _tem_ambiente():
		print("ZYLOS_AVISO a cena 3D não tem luz: no navegador os objetos saem pretos.")


# Sem luz e sem ambiente, só os modos do computador clareiam a cena; a versão web não.
func _tem_ambiente() -> bool:
	return root.world_3d.environment != null

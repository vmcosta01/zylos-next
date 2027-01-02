# Joga o jogo: cumpre as jogadas de um arquivo JSON e diz em qual delas parou.
extends SceneTree

var _seguras: Array[int] = []


func _initialize() -> void:
	var plano: Array = JSON.parse_string(FileAccess.get_file_as_string(OS.get_cmdline_user_args()[0]))
	change_scene_to_file(ProjectSettings.get_setting("application/run/main_scene", ""))
	await _passos(3)
	var r := {"feitas": 0, "motivo": ""}
	if current_scene == null:
		r.motivo = "a cena principal não abriu"
	else:
		for jogada: Dictionary in plano:
			r.motivo = await _fazer(jogada)
			if r.motivo != "":
				break
			r.feitas += 1
	r.cena = _variaveis()
	for codigo in _seguras.duplicate():
		_tecla(codigo, false)
	print("ZYLOS_JOGADAS ", JSON.stringify(r))
	quit()


func _fazer(j: Dictionary) -> String:
	var segundos := maxf(j.get("segundos", 0.0), 0.05)
	if j.has("esperar"):
		await _passos(_em_passos(j.esperar))
	elif j.has("clicar"):
		_clique(j.clicar, true)
		await _passos(_em_passos(segundos))
		_clique(j.clicar, false)
		await _passos(2)
	elif j.has("conferir"):
		return await _conferir(j.conferir, _em_passos(j.get("ate", 0)))
	else:
		var nome: String = j.get("tecla", j.get("segurar", j.get("soltar", "")))
		var codigo := OS.find_keycode_from_string(nome)
		if codigo == KEY_NONE:
			return "não existe a tecla " + nome
		if not j.has("soltar"):
			_tecla(codigo, true)
		if j.has("tecla"):
			await _passos(_em_passos(segundos))
		if not j.has("segurar"):
			_tecla(codigo, false)
		await _passos(2)
	return ""


func _conferir(conta: String, espera: int) -> String:
	var e := Expression.new()
	if e.parse(conta) != OK:
		return "não entendi a conta: " + e.get_error_text()
	var valor: Variant = null
	for i in espera + 1:
		if current_scene != null:
			valor = e.execute([], current_scene, false)
			if e.has_execute_failed():
				return "a conta falhou: " + e.get_error_text()
			if valor:
				return ""
		if i < espera:
			await physics_frame
	return "deu " + str(valor)


func _tecla(codigo: int, baixa: bool) -> void:
	if baixa:
		_seguras.append(codigo)
	else:
		_seguras.erase(codigo)
	var e := InputEventKey.new()
	e.keycode = codigo as Key
	e.physical_keycode = codigo as Key
	e.pressed = baixa
	if codigo < 128:
		e.unicode = codigo
	Input.parse_input_event(e)


func _clique(lugar: Array, baixo: bool) -> void:
	var ponto := Vector2(lugar[0], lugar[1])
	var movimento := InputEventMouseMotion.new()
	movimento.position = ponto
	movimento.global_position = ponto
	Input.parse_input_event(movimento)
	var e := InputEventMouseButton.new()
	e.button_index = MOUSE_BUTTON_LEFT
	e.position = ponto
	e.global_position = ponto
	e.pressed = baixo
	Input.parse_input_event(e)


func _em_passos(segundos: float) -> int:
	return roundi(segundos * Engine.physics_ticks_per_second)


func _passos(n: int) -> void:
	for i in n:
		await physics_frame


# As variáveis do roteiro da cena, para quem fez o jogo entender o que houve.
func _variaveis() -> String:
	var partes := PackedStringArray()
	if current_scene != null:
		for p in current_scene.get_property_list():
			if p.usage & PROPERTY_USAGE_SCRIPT_VARIABLE:
				partes.append("%s = %s" % [p.name, str(current_scene.get(p.name)).left(60)])
	return ", ".join(partes).left(600)

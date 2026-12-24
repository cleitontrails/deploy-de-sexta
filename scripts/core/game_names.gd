class_name GameNames
extends Resource
## Every proper name the game shows. Edit resources/names.tres; nothing else spells them out.
## Texts use placeholders such as {manager} and pass through [method fill] before being shown.

const PATH: String = "res://resources/names.tres"

@export_group("Company")
@export var company: String = ""
@export var company_long: String = ""

@export_group("People")
@export var manager: String = ""
@export var coworkers: PackedStringArray = PackedStringArray()

@export_group("Systems")
@export var deploy_system: String = "" ## The one whose deploy went wrong.
@export var expenses: String = ""
@export var projects: String = ""
@export var meetings: String = "" ## Announces the Manager.
@export var access: String = "" ## Runs the badge reader.


## The shared instance: the resource cache returns the same object to everybody.
static func current() -> GameNames:
	return load(PATH) as GameNames


func fill(text: String) -> String:
	var values: Dictionary[String, String] = {
		"company": company, "company_long": company_long, "manager": manager,
		"deploy_system": deploy_system, "expenses": expenses, "projects": projects,
		"meetings": meetings, "access": access,
	}
	for i: int in coworkers.size():
		values["coworker_%d" % (i + 1)] = coworkers[i]
	return text.format(values)

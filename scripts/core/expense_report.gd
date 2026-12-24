class_name ExpenseReport
extends RefCounted
## The rejected expense: find the receipt, attach it. The receipt may be found before anybody asks.

var has_receipt: bool = false
var attached: bool = false


func take_receipt() -> bool:
	if has_receipt:
		return false
	has_receipt = true
	return true


func can_attach(online: bool) -> bool:
	return online and has_receipt and not attached


func attach(online: bool) -> bool:
	if not can_attach(online):
		return false
	attached = true
	return true

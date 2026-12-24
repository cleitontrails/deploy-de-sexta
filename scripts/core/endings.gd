class_name Endings
extends RefCounted
## What the last screen says, by who left. Texts use the placeholders of GameNames.

const HEADINGS: Array[String] = ["VOCÊS SAÍRAM", "MAIS UM A SALVO", "QUASE TODOS", "NINGUÉM FICOU"]
const SUMMARIES: Array[String] = [
	"Final 1 de 4. Três ficaram lá em cima.",
	"Final 2 de 4. Dois ficaram lá em cima.",
	"Final 3 de 4. Um ficou lá em cima.",
	"Final completo. Na segunda, ninguém deu bom dia ao {manager}."]
const SAVED: Dictionary[Roster.Who, String] = {
	Roster.Who.EXPENSES: "{coworker_1}: despesa aprovada. 4 reais e 50.",
	Roster.Who.MEETING: "{coworker_2}: saiu da reunião sem se despedir.",
	Roster.Who.CONTRACT: "{coworker_3}: contrato renovado. Leu as letras miúdas.",
	Roster.Who.DEPLOY: "{coworker_4}: \"Nunca mais deploy na sexta.\""}
const LEFT: Dictionary[Roster.Who, String] = {
	Roster.Who.EXPENSES: "{coworker_1}: ainda em análise no {expenses}.",
	Roster.Who.MEETING: "{coworker_2}: ainda em reunião.",
	Roster.Who.CONTRACT: "{coworker_3}: trancado, com o contrato vencido.",
	Roster.Who.DEPLOY: "{coworker_4}: ainda no laço."}


static func heading(roster: Roster) -> String:
	return HEADINGS[clampi(roster.count(), 1, HEADINGS.size()) - 1]


static func summary(roster: Roster) -> String:
	return SUMMARIES[clampi(roster.count(), 1, SUMMARIES.size()) - 1]


## One for each colleague, always in the same order.
static func line(roster: Roster, who: Roster.Who) -> String:
	return SAVED[who] if roster.is_saved(who) else LEFT[who]

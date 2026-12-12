-- Writes engine/tests/fixtures/fireball-sorceress.pob, a small PoB2 build
-- code used by the engine tests. Run it from the repo root with:
--   npm run engine:fixture
-- (which runs pob-engine-host with this file in place of bridge.lua).
-- Regenerate it after bumping the PoB2 pin if its numbers change on purpose.

__bridge_library = true
local bridge = __host_load(__host_script_dir .. "/../bridge.lua")()
local main = bridge.main

main:SetMode("BUILD", false, "Fireball test build")
runCallback("OnFrame")
local build = bridge.build()

build.spec:SelectClass(build.spec.tree.classNameMap["Sorceress"] or 1)
build.characterLevel = 60
build.characterLevelAutoMode = false
build.skillsTab:PasteSocketGroup("Fireball 20/0  1\n")
build.itemsTab:CreateDisplayItemFromRaw([[
Rarity: RARE
Test Circlet
Twig Circlet
+60 to maximum Life
+30% to Fire Resistance
+25% to Cold Resistance
]])
build.itemsTab:AddDisplayItem()
build.buildFlag = true
runCallback("OnFrame")

local xmlText = build:SaveDB("code")
local code = bridge.encodePobCode(xmlText)
-- The working directory is engine/pob2/src.
local outPath = "../../tests/fixtures/fireball-sorceress.pob"
local f = assert(io.open(outPath, "wb"))
f:write(code, "\n")
f:close()
io.stderr:write("Wrote engine/tests/fixtures/fireball-sorceress.pob\n")

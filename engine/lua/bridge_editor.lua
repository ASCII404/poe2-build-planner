-- Build editor commands for bridge.lua: passive tree, class and ascendancy,
-- skill gems and items. Each change returns the new editor state plus fresh
-- stats, so the app can update everything from one answer.
--
-- Loaded by bridge.lua with require("bridge_editor")(ctx).

local t_insert = table.insert
local pobExtensions = require("pob_extensions")

-- Slots shown in the editor, in display order.
local GEAR_SLOTS = {
	"Weapon 1", "Weapon 2", "Helmet", "Body Armour", "Gloves", "Boots",
	"Amulet", "Ring 1", "Ring 2", "Belt",
	"Charm 1", "Charm 2", "Charm 3", "Flask 1", "Flask 2",
	"Weapon 1 Swap", "Weapon 2 Swap",
	-- Slots only some builds get (Path of Building shows them the same way):
	-- a third weapon set (Master at Arms' Manifold Master), a third ring
	-- (Ritualist's Unfurled Finger), Prospero's Coins (Assassin's Prospero's
	-- Blade) and Transcendent Limbs. The engine leaves out slots it doesn't
	-- know (Stable has no coins).
	"Weapon 1 Set 3", "Weapon 2 Set 3", "Ring 3",
	"Prospero's Coin 1", "Prospero's Coin 2",
	"Arm 1", "Arm 2", "Leg 1", "Leg 2",
}

-- Weapons in a set other than the first aren't counted in the stats.
local function offWeaponSet(slotName)
	return slotName:match("Swap$") or slotName:match("Set 3$")
end

-- What unlocks each extra slot: a flag the build's passives set.
local SLOT_FLAGS = {
	["Weapon 1 Set 3"] = "AdditionalWeaponSet", ["Weapon 2 Set 3"] = "AdditionalWeaponSet",
	["Ring 3"] = "AdditionalRingSlot",
	["Prospero's Coin 1"] = "EnableProsperosCoins", ["Prospero's Coin 2"] = "EnableProsperosCoins",
}

-- Whether the build has this slot (extra slots need their passive).
local function slotUnlocked(build, slotName)
	local flag = SLOT_FLAGS[slotName]
	if not flag then return true end
	local env = build.calcsTab and build.calcsTab.mainEnv
	return env and env.modDB and env.modDB:Flag(nil, flag) and true or false
end

local function fail(msg)
	error({ msg = msg })
end

local function strip(s)
	return s and StripEscapes(tostring(s)) or nil
end

return function(ctx)
	local commands = ctx.commands
	local getBuild = ctx.build
	local calcResult = ctx.calcResult
	local autoLevel = ctx.autoLevel

	local function requireBuild()
		local build = getBuild()
		if not build or not build.spec then
			fail("no build loaded; send load_build or new_build first")
		end
		return build
	end

	-- Runs PoB's frame loop so it rebuilds and recalculates after a change.
	-- The level follows the passives (see autoLevel in bridge.lua), so a
	-- change of passives can move it: autoLevel recalculates once more then.
	local function recalc(build)
		autoLevel()
	end

	---------------------------------------------------------------------------
	-- Tree data (sent once; it only changes when the tree version does)
	---------------------------------------------------------------------------

	local function treeData(build)
		local spec = build.spec
		local tree = spec.tree
		local scale = tree.scaleImage or 1
		local nodes, groups = { }, { }
		for id, node in pairs(spec.nodes) do
			if node.x and node.type ~= "OnlyImage" and not node.isProxy then
				local links = { }
				for _, other in ipairs(node.linked or { }) do
					-- Each connection once; skip links into hidden nodes.
					if other.id > id and other.x and other.type ~= "OnlyImage" and not other.isProxy then
						t_insert(links, other.id)
					end
				end
				local gid
				if node.group then
					gid = node.g or node.group.id
					if gid and not groups[tostring(gid)] then
						groups[tostring(gid)] = { x = node.group.x * scale, y = node.group.y * scale }
					end
				end
				local stats = { }
				-- Per line: "unsupported" (PoB leaves it out of the stats),
				-- "extension" (counted by our own rules) or "info" (changes
				-- nothing that is calculated); absent when PoB reads it.
				local status, anyStatus = { }, false
				local treeNode = tree.nodes[id] or node
				for i, line in ipairs(node.sd or { }) do
					t_insert(stats, strip(line))
					local s = pobExtensions.status(line)
					local parsed = treeNode.mods and treeNode.mods[i]
					if not s and parsed and not parsed.combined and (not parsed.list or parsed.extra) then
						s = "unsupported"
					end
					status[i] = s or false
					anyStatus = anyStatus or s ~= nil
				end
				local options
				if node.isAttribute and node.options then
					options = { }
					for i, opt in ipairs(node.options) do
						options[i] = strip(opt.dn or opt.name)
					end
				end
				t_insert(nodes, {
					id = id,
					x = math.floor(node.x * 10 + 0.5) / 10,
					y = math.floor(node.y * 10 + 0.5) / 10,
					name = strip(node.dn or node.name),
					type = node.type,
					stats = stats,
					stat_status = anyStatus and status or nil,
					ascendancy = node.ascendancyName,
					group = gid,
					orbit = node.o,
					attribute = node.isAttribute or nil,
					icon = node.icon,
					options = options,
					links = links,
				})
			end
		end
		local orbitRadii = { }
		for i, r in ipairs(tree.orbitRadii or { }) do
			orbitRadii[i] = r * scale
		end
		local classes = { }
		for cid, class in pairs(tree.classes) do
			local ascs = { }
			for aid, asc in pairs(class.classes or { }) do
				if aid ~= 0 and asc.name then
					local bg = asc.background
					t_insert(ascs, {
						id = aid,
						name = asc.name,
						start_node = asc.startNodeId,
						art = bg and bg.image or nil,
						art_x = bg and bg.x and bg.x * scale or nil,
						art_y = bg and bg.y and bg.y * scale or nil,
					})
				end
			end
			table.sort(ascs, function(a, b) return a.id < b.id end)
			t_insert(classes, {
				id = cid,
				name = class.name,
				start_node = class.startNodeId,
				art = class.background and class.background.image or nil,
				ascendancies = ascs,
			})
		end
		table.sort(classes, function(a, b) return a.id < b.id end)
		return {
			tree_version = spec.treeVersion,
			nodes = nodes,
			groups = groups,
			orbit_radii = orbitRadii,
			classes = classes,
		}
	end

	function commands.get_tree()
		return treeData(requireBuild())
	end

	---------------------------------------------------------------------------
	-- Editor state
	---------------------------------------------------------------------------

	-- Passive and ascendancy points spent and available, as PoB's top bar
	-- shows them, e.g. "12 / 123  0 / 24  0 / 24   2 / 8": passives,
	-- weapon set 1 and 2, ascendancy.
	local function pointsState(build)
		local used, ascUsed = build.spec:CountAllocNodes()
		local pointsText = build.controls.pointDisplay and strip(build.controls.pointDisplay.str) or ""
		local pairs_ = { }
		for a, b in pointsText:gmatch("(%d+)%s*/%s*(%d+)") do
			t_insert(pairs_, { tonumber(a), tonumber(b) })
		end
		return {
			used = pairs_[1] and pairs_[1][1] or used,
			max = pairs_[1] and pairs_[1][2] or nil,
			ascendancy_used = pairs_[#pairs_] and pairs_[#pairs_][1] or ascUsed,
			ascendancy_max = pairs_[#pairs_] and pairs_[#pairs_][2] or 8,
		}
	end

	local function treeState(build)
		local spec = build.spec
		local allocated = { }
		for id in pairs(spec.allocNodes) do
			t_insert(allocated, id)
		end
		table.sort(allocated)
		local attributes = { }
		for id, override in pairs(spec.hashOverrides or { }) do
			local node = spec.nodes[id]
			if node and node.isAttribute then
				attributes[tostring(id)] = strip(override.dn or override.name)
			end
		end
		local points = pointsState(build)
		return {
			points = points,
			class_id = spec.curClassId,
			class = spec.curClassName,
			ascendancy_id = spec.curAscendClassId ~= 0 and spec.curAscendClassId or nil,
			ascendancy = spec.curAscendClassName ~= "None" and spec.curAscendClassName or nil,
			allocated = allocated,
			attributes = attributes,
		}
	end

	local function skillsState(build)
		local groups = { }
		for i, group in ipairs(build.skillsTab.socketGroupList) do
			local gems = { }
			for _, gem in ipairs(group.gemList) do
				t_insert(gems, {
					name = gem.nameSpec,
					id = gem.gemId,
					level = gem.level,
					quality = gem.quality,
					enabled = gem.enabled ~= false,
					support = (gem.gemData and gem.gemData.grantedEffect and gem.gemData.grantedEffect.support) and true or false,
					color = gem.gemData and gem.gemData.grantedEffect and gem.gemData.grantedEffect.color or nil,
					icon = gem.gemData and gem.gemData.grantedEffect and gem.gemData.grantedEffect.icon ~= "" and gem.gemData.grantedEffect.icon or nil,
					error = gem.errMsg and strip(gem.errMsg) or nil,
				})
			end
			t_insert(groups, {
				index = i,
				label = group.label ~= "" and group.label or nil,
				enabled = group.enabled ~= false,
				source = (group.source or group.sourceItem or group.sourceNode) and true or nil,
				display = strip(group.displayLabel),
				full_dps = group.includeInFullDPS and true or nil,
				gems = gems,
			})
		end
		return { groups = groups, main_group = build.mainSocketGroup }
	end

	local function itemLines(item)
		local lines = { }
		for _, key in ipairs({ "enchantModLines", "runeModLines", "implicitModLines", "explicitModLines" }) do
			for _, ml in ipairs(item[key] or { }) do
				-- Skip lines of other variants, and show rolled values, not ranges.
				if ml.line and item:CheckModLineVariant(ml) then
					local text = itemLib.applyRange(ml.line, ml.range or main.defaultItemAffixQuality, ml.valueScalar or 1)
					-- PoB couldn't read the line, so it doesn't count in the stats.
					t_insert(lines, { text = strip(text), kind = (key:gsub("ModLines", "")),
						unsupported = ml.extra and true or nil,
						extension = pobExtensions.status(ml.line) or pobExtensions.status(text) })
				end
			end
		end
		return lines
	end

	-- Set in the Crafting section below: the crafter's settings for an item
	-- made in the crafter (nil for other items).
	local craftSpecOf
	local craftItem
	local equipGuideItems

	local function itemsState(build)
		local slots = { }
		local itemsTab = build.itemsTab
		for _, slotName in ipairs(GEAR_SLOTS) do
			local slot = itemsTab.slots[slotName]
			if slot then
				local item = slot.selItemId and slot.selItemId ~= 0 and itemsTab.items[slot.selItemId] or nil
				local entry = { slot = slotName }
				if not slotUnlocked(build, slotName) then
					-- The build hasn't unlocked it (an item can still sit there).
					entry.locked = true
				end
				if item then
					entry.item = {
						id = item.id,
						name = strip(item.title or item.name),
						base = item.baseName,
						rarity = plain and "RARE" or item.rarity,
						lines = itemLines(item),
						raw = item:BuildRaw(),
						craft = craftSpecOf and craftSpecOf(build, item) or nil,
					}
				end
				t_insert(slots, entry)
			end
		end
		local out = build.calcsTab and build.calcsTab.mainOutput
		return { slots = slots, charm_slots = out and tonumber(out.CharmLimit) or nil }
	end

	local function editorState(build)
		return {
			level = build.characterLevel,
			tree = treeState(build),
			skills = skillsState(build),
			items = itemsState(build),
		}
	end

	-- What every editing command returns.
	local function changed(build)
		local result = calcResult()
		result.editor = editorState(getBuild())
		return result
	end

	-- new_build (in bridge.lua) also returns the editor state.
	local baseNewBuild = commands.new_build
	function commands.new_build(req)
		local result = baseNewBuild(req)
		result.editor = editorState(getBuild())
		return result
	end

	function commands.get_state()
		local build = requireBuild()
		local result = calcResult()
		result.editor = editorState(build)
		return result
	end

	---------------------------------------------------------------------------
	-- Character
	---------------------------------------------------------------------------

	function commands.set_class(req)
		local build = requireBuild()
		local spec = build.spec
		local classId = tonumber(req.class_id) or spec.tree.classNameMap[req.class or ""]
		if not classId or not spec.tree.classes[classId] then
			fail("unknown class: " .. tostring(req.class_id or req.class))
		end
		if classId ~= spec.curClassId then
			-- Like PoB: changing class keeps the tree only if it stays connected.
			if spec:IsClassConnected(classId) or spec:CountAllocNodes() == 0 then
				spec:SelectClass(classId)
			else
				spec:ResetNodes()
				spec:SelectClass(classId)
			end
			spec:AddUndoState()
		end
		recalc(build)
		return changed(build)
	end

	function commands.set_ascendancy(req)
		local build = requireBuild()
		local spec = build.spec
		local ascId = tonumber(req.ascendancy_id) or 0
		if ascId ~= 0 and not spec.curClass.classes[ascId] then
			fail("unknown ascendancy for " .. tostring(spec.curClassName) .. ": " .. tostring(req.ascendancy_id))
		end
		if ascId ~= spec.curAscendClassId then
			-- Drop allocated nodes of the old ascendancy first.
			local oldName = spec.curAscendClassName
			for id, node in pairs(spec.allocNodes) do
				if node.ascendancyName and node.ascendancyName == oldName and node.type ~= "AscendClassStart" then
					spec:DeallocSingleNode(node)
				end
			end
			spec:SelectAscendClass(ascId)
			spec:AddUndoState()
		end
		recalc(build)
		return changed(build)
	end

	---------------------------------------------------------------------------
	-- Passive tree
	---------------------------------------------------------------------------

	local function getNode(build, id)
		local node = build.spec.nodes[tonumber(id) or -1]
		if not node then
			fail("unknown passive node: " .. tostring(id))
		end
		return node
	end

	-- PoE2 1.0's quest reward passives (newer PoB2) are free nodes with no
	-- links: they cost no point and need no path, so they are set directly.
	-- effectId picks the reward on a node that offers a choice.
	local function isQuestNode(node)
		return node.isFreeAllocate and tostring(node.stringId or ""):match("^QuestFlagRewardPassive") ~= nil
	end
	local function allocQuestNode(spec, node, effectId)
		local id = node.id
		local treeNode = spec.tree.nodes[id]
		if treeNode.isMultipleChoiceVariant then
			if effectId then
				spec:SwitchVariantNode(id, effectId)
			elseif not spec.hashOverrides[id] then
				spec:SwitchVariantNode(id, treeNode.options[1].effectId)
			end
		end
		node = spec.nodes[id]
		node.alloc = true
		node.allocMode = 0
		spec.allocNodes[id] = node
	end
	local function deallocQuestNode(spec, node)
		local id = node.id
		spec:DeallocSingleNode(spec.nodes[id])
		if spec.hashOverrides[id] then
			spec.hashOverrides[id] = nil
			spec:ReplaceNode(spec.nodes[id], spec.tree.nodes[id])
		end
	end

	-- Allocates the node (and the cheapest path to it) or, if it is
	-- allocated, removes it and everything that depends on it.
	function commands.toggle_node(req)
		local build = requireBuild()
		local spec = build.spec
		local node = getNode(build, req.node)
		if node.type == "ClassStart" or node.type == "AscendClassStart" then
			fail("start nodes can't be changed")
		end
		if isQuestNode(node) then
			if node.alloc then deallocQuestNode(spec, node) else allocQuestNode(spec, node) end
			spec:BuildAllDependsAndPaths()
		elseif node.alloc then
			spec:DeallocNode(node)
		else
			if node.ascendancyName and node.ascendancyName ~= spec.curAscendClassName then
				fail("that node belongs to the " .. node.ascendancyName .. " ascendancy")
			end
			if not node.path then
				fail("that node can't be reached from your allocated passives")
			end
			if node.isAttribute and req.attribute then
				spec.attributeIndex = tonumber(req.attribute)
			end
			local before = pointsState(build)
			local had = { }
			for id in pairs(spec.allocNodes) do
				had[id] = true
			end
			spec:AllocNode(node)
			recalc(build)
			-- Like the game, don't spend points you don't have: PoB itself
			-- only warns, so undo the allocation when it goes over.
			local after = pointsState(build)
			local over
			if after.max and after.used > after.max and after.used > before.used then
				over = string.format("not enough passive points: this needs %d more and you have %d left",
					after.used - before.used, math.max(0, after.max - before.used))
			elseif after.ascendancy_used > after.ascendancy_max and after.ascendancy_used > before.ascendancy_used then
				over = string.format("not enough ascendancy points: you have %d left",
					math.max(0, after.ascendancy_max - before.ascendancy_used))
			end
			if over then
				for id, n in pairs(spec.allocNodes) do
					if not had[id] then
						spec:DeallocSingleNode(n)
					end
				end
				spec:BuildAllDependsAndPaths()
				recalc(build)
				fail(over)
			end
		end
		spec:AddUndoState()
		recalc(build)
		return changed(build)
	end

	-- Attribute nodes ("+5 to any Attribute"): choose Strength, Dexterity or
	-- Intelligence (1, 2, 3).
	function commands.set_attribute(req)
		local build = requireBuild()
		local spec = build.spec
		local node = getNode(build, req.node)
		local index = tonumber(req.index)
		if not node.isAttribute then
			fail("that node isn't an attribute node")
		end
		if not index or not node.options or not node.options[index] then
			fail("attribute index must be 1, 2 or 3")
		end
		spec.attributeIndex = index
		if node.alloc then
			spec:SwitchAttributeNode(node.id, index)
			spec:BuildAllDependsAndPaths()
		end
		recalc(build)
		return changed(build)
	end

	-- Removes every main tree passive (weapon set passives included). The
	-- ascendancy's passives stay (Reset ascendancy clears those), and so do
	-- quest reward passives, which aren't bought with points.
	function commands.reset_tree()
		local build = requireBuild()
		local spec = build.spec
		local drop = { }
		for id, node in pairs(spec.allocNodes) do
			if node.type ~= "ClassStart" and node.type ~= "AscendClassStart"
				and not node.ascendancyName and not isQuestNode(node) then
				drop[#drop + 1] = id
			end
		end
		for _, id in ipairs(drop) do
			spec:DeallocSingleNode(spec.nodes[id])
		end
		spec:BuildAllDependsAndPaths()
		build.spec:AddUndoState()
		recalc(build)
		return changed(build)
	end

	-- What allocating (or removing) a node would do, without changing the
	-- build: the nodes on the path and PoB's own stat comparison lines.
	function commands.preview_node(req)
		local build = requireBuild()
		local spec = build.spec
		local node = getNode(build, req.node)
		local path = (node.alloc and node.depends) or node.path or { }
		local pathIds, pathNodes = { }, { }
		for _, n in ipairs(path) do
			t_insert(pathIds, n.id)
			pathNodes[n] = true
		end
		local lines = { }
		local fakeTooltip = {
			AddLine = function(_, _, text)
				local s = strip(text)
				if s and s ~= "" then t_insert(lines, s) end
			end,
			AddSeparator = function() end,
		}
		local calcFunc, calcBase = build.calcsTab:GetMiscCalculator(build)
		if calcFunc then
			local output
			if node.alloc then
				output = calcFunc({ removeNodes = pathNodes })
			elseif #pathIds > 0 then
				output = calcFunc({ addNodes = pathNodes })
			end
			if output then
				build:AddStatComparesToTooltip(fakeTooltip, calcBase, output,
					node.alloc and "Removing this will give you:" or "Allocating this will give you:", #pathIds)
			end
		end
		local stats = { }
		for _, line in ipairs(node.sd or { }) do
			t_insert(stats, strip(line))
		end
		return {
			id = node.id,
			name = strip(node.dn or node.name),
			type = node.type,
			stats = stats,
			allocated = node.alloc and true or false,
			reachable = (node.alloc or node.path) and true or false,
			path = pathIds,
			changes = lines,
		}
	end

	---------------------------------------------------------------------------
	-- Skills
	---------------------------------------------------------------------------

	function commands.list_gems()
		local build = requireBuild()
		local gems = { }
		for id, gem in pairs(build.data.gems) do
			local effect = gem.grantedEffect
			-- Like PoB's gem picker: leave out skills only items or passives grant.
			if not gem.uniqueTriggered and gem.name and not (effect and (effect.fromItem or effect.fromTree)) then
				local levels = effect and effect.levels
				t_insert(gems, {
					id = id,
					name = gem.name,
					support = (effect and effect.support) and true or false,
					tags = gem.tagString,
					type = gem.gemType,
					max_level = gem.naturalMaxLevel,
					-- 1 strength (red), 2 dexterity (green), 3 intelligence (blue).
					color = effect and effect.color or nil,
					-- Game texture path; the app maps it to public/gem-art sheets.
					icon = effect and effect.icon ~= "" and effect.icon or nil,
					level_req = levels and levels[1] and levels[1].levelRequirement or nil,
					description = effect and effect.description and strip(effect.description) or nil,
					req = { str = gem.reqStr, dex = gem.reqDex, int = gem.reqInt },
				})
			end
		end
		table.sort(gems, function(a, b) return a.name < b.name end)
		return { gems = gems }
	end

	-- Support gems that can support the active skill of a skill group
	-- (1-based, as in PoB's socket group list), as PoB's gem picker decides.
	function commands.support_fit(req)
		local build = requireBuild()
		local group = build.skillsTab.socketGroupList[tonumber(req.group) or 0]
		local names = { }
		local skills = group and group.displaySkillList
		if skills and skills[1] then
			local seen = { }
			for _, gem in pairs(build.data.gems) do
				local effect = gem.grantedEffect
				if effect and effect.support and not effect.fromItem and not effect.fromTree and not seen[gem.name] then
					for _, activeSkill in ipairs(skills) do
						local ok, fits = pcall(calcLib.canGrantedEffectSupportActiveSkill, effect, activeSkill)
						if ok and fits then
							seen[gem.name] = true
							t_insert(names, gem.name)
							break
						end
					end
				end
			end
			table.sort(names)
		end
		return { names = names }
	end

	-- Replaces the build's skill groups with the given list:
	-- [{label?, enabled?, gems: [{name, level?, quality?, enabled?}]}]
	-- Groups granted by items or passives are kept as PoB made them.
	function commands.set_skills(req)
		local build = requireBuild()
		local skillsTab = build.skillsTab
		if type(req.groups) ~= "table" then
			fail("set_skills needs a groups list")
		end
		local kept = { }
		for _, group in ipairs(skillsTab.socketGroupList) do
			if group.source or group.sourceItem or group.sourceNode then
				t_insert(kept, group)
			end
		end
		local list = { }
		for _, g in ipairs(req.groups) do
			local gemList = { }
			for _, gem in ipairs(g.gems or { }) do
				if type(gem.name) == "string" and gem.name ~= "" then
					-- A gem id picks the gem exactly where several share a
					-- name (Parry, Shred); it is ignored if the name changed.
					local byId = type(gem.id) == "string" and build.data.gems[gem.id] or nil
					if byId and byId.name ~= gem.name then byId = nil end
					t_insert(gemList, {
						gemId = byId and gem.id or nil,
						nameSpec = gem.name,
						level = tonumber(gem.level) or 20,
						quality = tonumber(gem.quality) or 0,
						enabled = gem.enabled ~= false,
						count = 1,
						enableGlobal1 = true,
						enableGlobal2 = true,
					})
				end
			end
			if #gemList > 0 then
				local group = { label = g.label or "", enabled = g.enabled ~= false, gemList = gemList,
					includeInFullDPS = g.full_dps and true or nil }
				skillsTab:ProcessSocketGroup(group)
				-- PoE2 support gems have no level or quality: every support has
				-- one level in PoB's data and no quality stats, and tiers (I, II,
				-- III) are separate gems. Keep them at 1 / 0 whatever was sent.
				for _, gem in ipairs(gemList) do
					local effect = gem.gemData and gem.gemData.grantedEffect
					if effect and effect.support then
						gem.level = 1
						gem.quality = 0
					end
				end
				t_insert(list, group)
			end
		end
		for _, group in ipairs(kept) do
			t_insert(list, group)
		end
		wipeTable(skillsTab.socketGroupList)
		for _, group in ipairs(list) do
			t_insert(skillsTab.socketGroupList, group)
		end
		local main = tonumber(req.main_group)
		if main and main >= 1 and main <= #list then
			build.mainSocketGroup = main
		elseif build.mainSocketGroup > #list then
			build.mainSocketGroup = math.max(1, #list)
		end
		if skillsTab.controls.groupList then
			skillsTab.controls.groupList.selIndex = nil
			skillsTab.controls.groupList.selValue = nil
		end
		skillsTab:SetDisplayGroup(nil)
		skillsTab:AddUndoState()
		recalc(build)
		return changed(build)
	end

	function commands.set_main_skill(req)
		local build = requireBuild()
		local index = tonumber(req.group)
		if not index or not build.skillsTab.socketGroupList[index] then
			fail("no skill group " .. tostring(req.group))
		end
		build.mainSocketGroup = index
		recalc(build)
		return changed(build)
	end

	-- Counts a skill group in the build's combined damage (PoB's "Include
	-- in Full DPS"), or stops counting it. Works for granted groups too.
	function commands.set_full_dps(req)
		local build = requireBuild()
		local index = tonumber(req.group)
		local group = index and build.skillsTab.socketGroupList[index]
		if not group then
			fail("no skill group " .. tostring(req.group))
		end
		group.includeInFullDPS = req.on and true or nil
		build.skillsTab:AddUndoState()
		recalc(build)
		return changed(build)
	end

	-- Runs PoB's breakdown control (what its sidebar and Calcs tab show on
	-- hover) over `displayData` and returns its sections as plain text lines
	-- and tables. `title` heads the first section.
	local function breakdownSections(build, displayData, actorName, title, out)
		local control = build.controls.breakdown
		control:SetBreakdownData()
		local ok = pcall(control.SetBreakdownData, control, displayData, false, actorName)
		local first = #out + 1
		if ok then
			for _, section in ipairs(control.sectionList or { }) do
				if section.type == "TEXT" then
					local lines = { }
					for _, text in ipairs(section.lines or { }) do
						if type(text) == "string" then t_insert(lines, strip(text)) end
					end
					if lines[1] then t_insert(out, { kind = "text", lines = lines }) end
				elseif section.type == "TABLE" then
					-- Keep only columns that have something in them.
					local cols, rows = { }, { }
					for _, col in ipairs(section.colList or { }) do
						for _, row in ipairs(section.rowList or { }) do
							local v = row[col.key]
							if v ~= nil and v ~= "" then
								t_insert(cols, col)
								break
							end
						end
					end
					for _, row in ipairs(section.rowList or { }) do
						local cells = { }
						for i, col in ipairs(cols) do
							local v = row[col.key]
							cells[i] = (type(v) == "string" or type(v) == "number") and strip(v) or ""
						end
						t_insert(rows, cells)
					end
					local labels = { }
					for i, col in ipairs(cols) do labels[i] = strip(col.label) end
					if rows[1] then
						t_insert(out, { kind = "table", label = section.label and strip(section.label) or nil,
							footer = section.footer and strip(section.footer) or nil, columns = labels, rows = rows })
					end
				end
			end
		end
		control:SetBreakdownData()
		if title and out[first] then out[first].title = title end
		return out
	end

	local DAMAGE_TYPES = { "Physical", "Lightning", "Cold", "Fire", "Chaos" }
	local TYPE_MODS = {
		Physical = { "PhysicalDamage" }, Lightning = { "LightningDamage", "ElementalDamage" },
		Cold = { "ColdDamage", "ElementalDamage" }, Fire = { "FireDamage", "ElementalDamage" }, Chaos = { "ChaosDamage" },
	}

	-- Where the main skill's DPS comes from: hit DPS, average hit, each damage
	-- type's base and scaling, all increased/more damage modifiers with their
	-- sources, speed and crit, each from PoB's own breakdowns.
	local function dpsBreakdown(build)
		local out = { }
		local env = build.calcsTab.mainEnv
		local output = env and env.player and env.player.output or { }
		local attack = env and env.player.mainSkill and env.player.mainSkill.skillFlags and env.player.mainSkill.skillFlags.attack
		breakdownSections(build, { { breakdown = "TotalDPS" }, { label = "DPS multiplier", modName = "DPS", cfg = "skill" } }, "player", "Hit DPS", out)
		breakdownSections(build, { { breakdown = "AverageHit" } }, "player", "Average hit", out)
		local names = { "Damage" }
		for _, t in ipairs(DAMAGE_TYPES) do
			if (output[t .. "Max"] or 0) > 0 then
				breakdownSections(build, { { breakdown = t } }, "player", t .. " damage", out)
				for _, n in ipairs(TYPE_MODS[t]) do
					local seen = false
					for _, m in ipairs(names) do if m == n then seen = true end end
					if not seen then t_insert(names, n) end
				end
			end
		end
		breakdownSections(build, { { label = "Damage modifiers", modName = names, cfg = "skill" } }, "player", "Damage modifiers", out)
		breakdownSections(build, { { breakdown = "Speed" }, { label = "Speed modifiers", modName = "Speed", cfg = "skill" } }, "player",
			attack and "Attack speed" or "Cast speed", out)
		breakdownSections(build, { { breakdown = "CritChance" }, { label = "Crit chance modifiers", modName = "CritChance", cfg = "skill" } }, "player", "Crit chance", out)
		breakdownSections(build, { { label = "Crit damage modifiers", modName = "CritMultiplier", cfg = "skill" } }, "player", "Crit damage", out)
		return out
	end

	-- Where a number in the stats sidebar comes from, as PoB explains it.
	-- `line` is a sidebar line's `line` from calculate; `stat` finds the first
	-- line with that breakdown key; `key` is any Calcs-tab breakdown (e.g.
	-- "Lightning"); stat "dps" explains the main skill's damage in full.
	function commands.stat_breakdown(req)
		local build = requireBuild()
		if req.stat == "dps" then
			return { label = "DPS", sections = dpsBreakdown(build) }
		end
		local list = build.controls.statBox and build.controls.statBox.list or { }
		local index = tonumber(req.line)
		local line = index and list[index]
		if not line and type(req.stat) == "string" then
			for _, l in ipairs(list) do
				if l.breakdown == req.stat then line = l break end
			end
		end
		if not line and type(req.key) == "string" then
			line = { breakdown = req.key, actorName = req.minion and "minion" or "player", req.key }
		end
		if not line or not line.breakdown then
			return { sections = { } }
		end
		local data = build:GetSidebarBreakdown(line.breakdown, line.modNames, line.ignoredSections, line.actorName)
		return { label = (strip(line[1] or ""):gsub(":%s*$", "")), sections = breakdownSections(build, data, line.actorName, nil, { }) }
	end

	-- Numbers worth showing for one calculated skill; missing ones are left out.
	local SKILL_KEYS = {
		"TotalDPS", "CombinedDPS", "AverageHit", "AverageDamage", "Speed", "HitChance",
		"CritChance", "CritMultiplier", "TotalDot", "BleedDPS", "IgniteDPS", "PoisonDPS",
		"ImpaleDPS", "DecayDPS", "WithDotDPS", "ManaCost", "ManaPerSecondCost",
		"LifeCost", "AreaOfEffectRadiusMetres", "ProjectileCount", "Duration",
	}
	local function pickOutput(output)
		local out = { }
		for _, key in ipairs(SKILL_KEYS) do
			local v = output and output[key]
			if type(v) == "number" and v == v and v ~= math.huge and v ~= -math.huge then
				out[key] = v
			end
		end
		return out
	end

	-- Every enabled skill group calculated as if it were the main skill, with
	-- the rest of the build as it is (the way PoB's Calcs tab and Full DPS do
	-- it), plus PoB's combined damage of the groups marked for Full DPS.
	function commands.skill_damage()
		local build = requireBuild()
		local calcs = build.calcsTab.calcs
		local savedMain = build.mainSocketGroup
		local skills = { }
		for i, group in ipairs(build.skillsTab.socketGroupList) do
			local hasActive = false
			for _, gem in ipairs(group.gemList or { }) do
				local effect = gem.gemData and gem.gemData.grantedEffect
				if gem.enabled ~= false and effect and not effect.support then
					hasActive = true
				end
			end
			if group.enabled ~= false and (hasActive or group.source) then
				local ok, env = pcall(calcs.initEnv, build, "CALCULATOR", { mainSocketGroup = i })
				if ok and env then
					ok = pcall(calcs.perform, env)
				end
				local skill = ok and env and env.player.mainSkill
				if skill and skill.socketGroup == group and skill.activeEffect then
					local effect = skill.activeEffect.grantedEffect
					local statSet = skill.activeEffect.statSetCalcs or skill.activeEffect.statSet
					local flags = statSet and statSet.skillFlags or skill.skillFlags or { }
					local entry = {
						group = i,
						name = strip(calcs.getActiveSkillDisplayName(skill)),
						icon = effect.icon ~= "" and effect.icon or nil,
						color = effect.color,
						part = skill.skillPartName and strip(skill.skillPartName) or nil,
						main = i == savedMain or nil,
						full_dps = group.includeInFullDPS and true or nil,
						kind = flags.attack and "attack" or flags.spell and "spell" or nil,
						stats = pickOutput(env.player.output),
					}
					if env.minion and env.minion.output then
						entry.minion = env.minion.minionData and strip(env.minion.minionData.name) or "Minion"
						entry.minion_stats = pickOutput(env.minion.output)
					end
					t_insert(skills, entry)
				end
			end
		end
		build.mainSocketGroup = savedMain
		local out = build.calcsTab.mainOutput or { }
		local combo = { }
		for _, s in ipairs(out.SkillDPS or { }) do
			t_insert(combo, { name = strip(s.name), dps = s.dps, count = s.count,
				part = s.skillPart and s.skillPart ~= "" and strip(s.skillPart) or nil })
		end
		return {
			skills = skills,
			full_dps = (type(out.FullDPS) == "number" and out.FullDPS == out.FullDPS) and out.FullDPS or 0,
			full_dps_skills = combo,
		}
	end

	---------------------------------------------------------------------------
	-- Items
	---------------------------------------------------------------------------

	local function removeFromSlot(build, slotName)
		local itemsTab = build.itemsTab
		local slot = itemsTab.slots[slotName]
		if slot and slot.selItemId and slot.selItemId ~= 0 then
			local item = itemsTab.items[slot.selItemId]
			if item then
				itemsTab:DeleteItem(item, true)
			else
				slot:SetSelItemId(0)
			end
		end
	end

	-- Equips an item from its text (as copied in game with Ctrl+C, or from
	-- PoB). Without a slot, it goes into the first slot it fits, preferring
	-- an empty one.
	-- PoB fills its unique list a little at a time on each frame after
	-- startup; run frames until it's complete so searches see every item.
	local function waitForUniques()
		local frames = 0
		while main.uniqueDB.loading and frames < 5000 do
			runCallback("OnFrame")
			frames = frames + 1
		end
	end

	-- A plain (normal rarity) item of a base type, the way PoB's "Craft
	-- item" makes one: the base's implicits, empty sockets, no explicit mods.
	local function makeBaseItem(entry)
		local base = entry.base
		local item = new("Item"):Item()
		item.name = entry.name
		item.base = base
		item.baseName = entry.name
		item.charmLimit = base.charmLimit
		item.spiritValue = base.spiritValue
		item.buffModLines = { }
		item.enchantModLines = { }
		item.runeModLines = { }
		item.classRequirementModLines = { }
		item.implicitModLines = { }
		item.explicitModLines = { }
		item.sockets = { }
		item.runes = { }
		item.quality = base.quality and 0 or nil
		if base.socketLimit and (base.weapon or base.armour or base.tags.wand or base.tags.staff or base.tags.sceptre) then
			for i = 1, base.socketLimit do
				t_insert(item.sockets, { group = 0 })
			end
			item.itemSocketCount = #item.sockets
		end
		item.rarity = "NORMAL"
		if base.implicit then
			local i = 1
			for line in base.implicit:gmatch("[^\n]+") do
				local modList, extra = modLib.parseMod(line)
				t_insert(item.implicitModLines, { line = line, extra = extra, modList = modList or { },
					modTags = base.implicitModTypes and base.implicitModTypes[i] or { } })
				i = i + 1
			end
		end
		if base.variantList then
			item.variantList = copyTable(base.variantList, true)
			item.variant = 1
			item.baseLines = { }
		end
		if base.type == "Jewel" and base.subType == "Radius" then
			item.jewelRadiusLabel = "Small"
		end
		item:NormaliseQuality()
		item:BuildAndParseRaw()
		return item
	end

	-- Every base type PoB knows, with a plain item of each for slot checks.
	local baseCatalog
	local function allBases(build)
		if not baseCatalog then
			baseCatalog = { list = { }, byId = { }, byName = { } }
			for typeName, list in pairs(build.data.itemBaseLists) do
				for _, entry in ipairs(list) do
					local ok, item = pcall(makeBaseItem, entry)
					if ok and item and item.base then
						local rec = { entry = entry, item = item, typeName = typeName }
						t_insert(baseCatalog.list, rec)
						baseCatalog.byId[entry.id or entry.name] = rec
						baseCatalog.byName[entry.name] = baseCatalog.byName[entry.name] or rec
					end
				end
			end
			table.sort(baseCatalog.list, function(a, b) return a.entry.label < b.entry.label end)
		end
		return baseCatalog
	end

	function commands.equip_item(req)
		local build = requireBuild()
		local itemsTab = build.itemsTab
		local text = req.text
		if req.unique then
			waitForUniques()
			local u = main.uniqueDB.list[req.unique]
			if not u then
				fail("unknown unique item: " .. tostring(req.unique))
			end
			text = u.raw
		elseif req.base_id then
			local rec = allBases(build).byId[req.base_id]
			if not rec then
				fail("unknown base type: " .. tostring(req.base_id))
			end
			text = makeBaseItem(rec.entry):BuildRaw()
		end
		if type(text) ~= "string" or not text:match("%S") then
			fail("paste the item's text first")
		end
		local item = new("Item"):Item(text)
		if not item.base then
			fail("PoB couldn't read that item. Copy it in game with Ctrl+C (or from PoB) and paste the whole text.")
		end
		local slotName = req.slot
		if slotName then
			if not itemsTab.slots[slotName] then
				fail("unknown slot: " .. tostring(slotName))
			end
			if not itemsTab:IsItemValidForSlot(item, slotName) then
				fail((item.baseName or "That item") .. " can't go in " .. slotName)
			end
		else
			local firstValid
			for _, name in ipairs(GEAR_SLOTS) do
				local slot = itemsTab.slots[name]
				if slot and slotUnlocked(build, name) and itemsTab:IsItemValidForSlot(item, name) then
					firstValid = firstValid or name
					if not slot.selItemId or slot.selItemId == 0 then
						slotName = name
						break
					end
				end
			end
			slotName = slotName or firstValid
			if not slotName then
				fail("there's no gear slot for " .. tostring(item.baseName))
			end
		end
		removeFromSlot(build, slotName)
		itemsTab:AddItem(item, true)
		itemsTab.slots[slotName]:SetSelItemId(item.id)
		itemsTab:PopulateSlots()
		itemsTab:AddUndoState()
		recalc(build)
		return changed(build)
	end

	function commands.unequip_item(req)
		local build = requireBuild()
		if not build.itemsTab.slots[req.slot or ""] then
			fail("unknown slot: " .. tostring(req.slot))
		end
		removeFromSlot(build, req.slot)
		build.itemsTab:PopulateSlots()
		build.itemsTab:AddUndoState()
		recalc(build)
		return changed(build)
	end

	---------------------------------------------------------------------------
	-- In-game Build Planner files (.build)
	-- https://www.pathofexile.com/developer/docs/game
	---------------------------------------------------------------------------

	-- "<b>{<m>{Step #1}}" -> "Step #1"
	local function stripMarkup(text)
		if type(text) ~= "string" then return nil end
		local out = text:gsub("\r\n", "\n")
		local prev
		repeat
			prev = out
			out = out:gsub("<[%w%(%), ]*>{", "")
		until out == prev
		out = out:gsub("}", "")
		return out
	end

	local function inInterval(interval, level)
		if type(interval) == "number" then return level >= interval end
		if type(interval) ~= "table" then return true end
		local lo, hi = tonumber(interval[1]) or 0, tonumber(interval[2]) or 100
		return level >= lo and level <= hi
	end

	-- The guide's stages: the level ranges in which its passives, skills,
	-- supports and gear are all the same. Every level range in the file
	-- starts a stage at its first level and ends one after its last, so
	-- [0, 15] and [16, 100] on skills plus [0, 30] on a passive give
	-- 0-15, 16-30 and 31-100. A file without level ranges has no stages.
	local function buildFileStages(file)
		local cuts, seen = { }, { }
		local function cut(level)
			level = math.floor(tonumber(level) or 0)
			if level >= 0 and level <= 100 and not seen[level] then
				seen[level] = true
				t_insert(cuts, level)
			end
		end
		local function add(entry)
			local li = type(entry) == "table" and entry.level_interval
			if type(li) == "number" then
				cut(li)
			elseif type(li) == "table" then
				local lo, hi = tonumber(li[1]) or 0, tonumber(li[2]) or 100
				cut(lo)
				if hi < 100 then cut(hi + 1) end
			end
		end
		for _, p in ipairs(type(file.passives) == "table" and file.passives or { }) do add(p) end
		for _, sk in ipairs(type(file.skills) == "table" and file.skills or { }) do
			add(sk)
			for _, sup in ipairs(type(sk) == "table" and type(sk.support_skills) == "table" and sk.support_skills or { }) do add(sup) end
		end
		for _, slot in ipairs(type(file.inventory_slots) == "table" and file.inventory_slots or { }) do add(slot) end
		table.sort(cuts)
		local stages = { }
		for i, from in ipairs(cuts) do
			t_insert(stages, { from = from, to = cuts[i + 1] and cuts[i + 1] - 1 or 100 })
		end
		return stages
	end

	-- The campaign's level ranges, from PoB's quest data: each act ends at
	-- the area level of its last quest and the next one starts after it.
	-- The interludes (and the epilogue after them) are one part; the
	-- endgame starts after them. Players are often a few levels above or
	-- below these, so they only name a guide's stages.
	local function campaignActs(build)
		-- Newer PoB2 (PoE2 1.0) has no quest table; its build keeps a table
		-- of the level each act starts at (the last entry is the endgame).
		if not data.questRewards and build and type(build.acts) == "table" and build.acts[2] then
			local acts = { }
			for i, act in ipairs(build.acts) do
				local nextAct = build.acts[i + 1]
				local from = math.max(1, tonumber(act.level) or 1)
				local to = nextAct and (tonumber(nextAct.level) or 101) - 1 or 100
				if to >= from then
					t_insert(acts, { name = nextAct and ("Act " .. i) or "Endgame", from = from, to = to })
				end
			end
			return acts
		end
		local parts, order = { }, { }
		for _, quest in ipairs(data.questRewards or { }) do
			local act, level = tonumber(quest.Act), tonumber(quest.AreaLevel)
			if act and level then
				local desc = type(quest.Description) == "string" and quest.Description or ""
				local name = (desc:match("^Interlude") or desc:match("^Epilog")) and "Interludes" or ("Act " .. act)
				if not parts[name] then
					parts[name] = { name = name, act = act, to = level }
					t_insert(order, parts[name])
				else
					parts[name].act = math.min(parts[name].act, act)
					parts[name].to = math.max(parts[name].to, level)
				end
			end
		end
		table.sort(order, function(a, b) return a.act < b.act end)
		local acts, from = { }, 1
		for _, part in ipairs(order) do
			if part.to >= from then
				t_insert(acts, { name = part.name, from = from, to = part.to })
				from = part.to + 1
			end
		end
		if acts[1] and from <= 100 then
			t_insert(acts, { name = "Endgame", from = from, to = 100 })
		end
		return acts
	end

	local function findGem(build, id)
		if type(id) ~= "string" then return nil end
		local gem = build.data.gems[id] or build.data.gems[(id:gsub("/Gem/", "/Gems/"))]
		if gem then return gem end
		for _, g in pairs(build.data.gems) do
			if g.gameId == id then return g end
		end
	end

	---------------------------------------------------------------------------
	-- Build overview: what each equipped item does for the build
	---------------------------------------------------------------------------

	-- Words in passive stat text that point at this slot or item type.
	local function itemKeywords(slotName, item)
		local words = { }
		local slotBase = slotName:gsub(" Swap$", ""):gsub(" Set 3$", ""):gsub(" %d+$", ""):gsub("^Prospero's ", "")
		if slotBase ~= "Weapon" then
			t_insert(words, slotBase)
		end
		local itemType = item.base and item.base.type
		if itemType and itemType ~= slotBase then
			local short = itemType:gsub("^One Hand ", ""):gsub("^Two Hand ", "")
			t_insert(words, short)
			if itemType:match("^One Hand") then t_insert(words, "One Handed") end
			if itemType:match("^Two Hand") or itemType == "Staff" or itemType == "Bow" or itemType == "Crossbow" then
				t_insert(words, "Two Handed")
			end
			if itemType == "Staff" then
				t_insert(words, "Quarterstav")
				t_insert(words, "Stav")
			elseif itemType == "Focus" then
				t_insert(words, "Foci")
			end
		end
		return words
	end

	local function hasWord(text, word)
		return text:find("%f[%w]" .. word:gsub("%p", "%%%0")) ~= nil
	end

	-- Allocated passives whose text names the item's slot or type, or one of
	-- the defences the item has (global defence bonuses scale it too).
	local function treeBonuses(build, slotName, item)
		local words = itemKeywords(slotName, item)
		local defences = { }
		local ad = item.armourData or { }
		if (ad.Armour or 0) > 0 then t_insert(defences, "Armour") end
		if (ad.Evasion or 0) > 0 then t_insert(defences, "Evasion") end
		if (ad.EnergyShield or 0) > 0 then t_insert(defences, "Energy Shield") end
		local out = { }
		for id, node in pairs(build.spec.allocNodes) do
			local lines = { }
			for _, raw in ipairs(node.sd or { }) do
				local line = strip(raw) or ""
				local named = false
				for _, w in ipairs(words) do
					if hasWord(line, w) then named = true break end
				end
				-- "from Equipped Gloves" etc. only counts for that slot.
				local otherSlot = line:find("Equipped") and not named
				local defence = false
				if not otherSlot then
					for _, d in ipairs(defences) do
						if hasWord(line, d) then defence = true break end
					end
				end
				if named or defence then
					t_insert(lines, line)
				end
			end
			if lines[1] and node.type ~= "ClassStart" and node.type ~= "AscendClassStart" then
				t_insert(out, { id = id, name = strip(node.dn or node.name), type = node.type, lines = lines })
			end
		end
		table.sort(out, function(a, b) return a.name < b.name end)
		return out
	end

	-- For every equipped item: its defences, what it changes in the build
	-- (PoB's own comparison of the build with and without it, as stat lines
	-- and raw numbers), and the allocated passives that boost it.
	-- What changes from output `before` to output `after`: PoB's own
	-- comparison lines (as in its tooltips) and the raw stat deltas.
	local function compareOutputs(build, before, after, header)
		local changes, deltas = { }, { }
		local fakeTooltip = {
			AddLine = function(_, _, text)
				local line = strip(text)
				if line and line ~= "" then t_insert(changes, line) end
			end,
			AddSeparator = function() end,
		}
		pcall(build.AddStatComparesToTooltip, build, fakeTooltip, before, after, header or "")
		if changes[1] == (header and strip(header)) then table.remove(changes, 1) end
		for _, key in ipairs(ctx.stat_keys or { }) do
			local a, b = before[key], after[key]
			if type(a) == "number" and type(b) == "number" and a == a and b == b
				and math.abs(b - a) > 1e-6 and math.abs(b) ~= math.huge and math.abs(a) ~= math.huge then
				deltas[key] = b - a
			end
		end
		return changes, deltas
	end

	function commands.item_impact()
		local build = requireBuild()
		local itemsTab = build.itemsTab
		local calcFunc, calcBase = build.calcsTab:GetMiscCalculator(build)
		local statKeys = ctx.stat_keys or { }
		local result = { }
		for _, slotName in ipairs(GEAR_SLOTS) do
			local slot = itemsTab.slots[slotName]
			local item = slot and slot.selItemId and slot.selItemId ~= 0 and itemsTab.items[slot.selItemId] or nil
			if item then
				local entry = { slot = slotName, name = strip(item.title or item.name), changes = { }, deltas = { } }
				local ad = item.armourData
				if ad then
					entry.defences = {
						armour = ad.Armour, evasion = ad.Evasion,
						energy_shield = ad.EnergyShield, ward = ad.Ward,
					}
				end
				if calcFunc and not offWeaponSet(slotName) then
					local ok, without = pcall(calcFunc, { repSlotName = slotName, repItem = nil })
					if ok and without then
						-- Base = build without the item, compare = build as it is.
						entry.changes, entry.deltas = compareOutputs(build, without, calcBase, "This item gives you:")
					end
				end
				entry.tree = treeBonuses(build, slotName, item)
				t_insert(result, entry)
			end
		end
		return { items = result }
	end

	-- Item check: an item's text (as Ctrl+C in the game copies it) against
	-- the build, for every gear slot it fits. Changes nothing.
	-- {text} -> {name, base, rarity, lines, level_req, stats, slots = {{slot, current?, changes, deltas}}}
	function commands.check_item(req)
		local build = requireBuild()
		local itemsTab = build.itemsTab
		local text = type(req.text) == "string" and req.text:gsub("\r\n", "\n") or ""
		if not text:match("%S") then
			fail("copy an item first: hover it in the game and press Ctrl+C")
		end
		local ok, item = pcall(function() return new("Item"):Item(text) end)
		if not ok or not item or not item.base then
			fail("that doesn't look like an item. Hover the item in the game, press Ctrl+C, then the hotkey")
		end
		local result = {
			name = strip(item.title or item.name or item.baseName),
			base = item.baseName,
			rarity = item.rarity,
			lines = itemLines(item),
			level_req = item.requirements and item.requirements.level or nil,
			slots = { },
		}
		local calcFunc, calcBase = build.calcsTab:GetMiscCalculator(build)
		-- The build's stats now, so changes can be shown as percentages.
		result.stats = { }
		for _, key in ipairs(ctx.stat_keys or { }) do
			local v = calcBase and calcBase[key]
			if type(v) == "number" and v == v and math.abs(v) ~= math.huge then result.stats[key] = v end
		end
		for _, slotName in ipairs(GEAR_SLOTS) do
			local slot = itemsTab.slots[slotName]
			if slot and not offWeaponSet(slotName) and slotUnlocked(build, slotName) and itemsTab:IsItemValidForSlot(item, slotName) then
				local current = slot.selItemId and slot.selItemId ~= 0 and itemsTab.items[slot.selItemId] or nil
				local entry = { slot = slotName, current = current and strip(current.title or current.name) or nil, changes = { }, deltas = { } }
				if calcFunc then
					local okCalc, withItem = pcall(calcFunc, { repSlotName = slotName, repItem = item })
					if okCalc and withItem then
						entry.changes, entry.deltas = compareOutputs(build, calcBase, withItem, "")
					end
				end
				t_insert(result.slots, entry)
			end
		end
		return result
	end

	-- Loads a .build file as the current build: class and ascendancy,
	-- passives in the file's order, and the skills for one level stage.
	-- `level` picks the stage (default: the last one). Gear is equipped from
	-- the file's uniques and gear notes unless `items` is false.
	function commands.import_build_file(req)
		local dkjson = require("dkjson")
		local file = type(req.json) == "string" and dkjson.decode((req.json:gsub("^\239\187\191", ""))) or nil
		if type(file) ~= "table" or type(file.name) ~= "string" then
			fail("that isn't a .build file (no build name found)")
		end
		main:SetMode("BUILD", false, file.name)
		runCallback("OnFrame")
		local build = requireBuild()
		local spec = build.spec
		local unresolved = { }

		-- Class and ascendancy, from the ascendancy's internal id ("Shadow1").
		if type(file.ascendancy) == "string" then
			local found = false
			for classId, class in pairs(spec.tree.classes) do
				for ascId, asc in pairs(class.classes or { }) do
					if asc.internalId == file.ascendancy then
						spec:SelectClass(classId)
						spec:SelectAscendClass(ascId)
						found = true
					end
				end
			end
			if not found then t_insert(unresolved, "ascendancy " .. file.ascendancy) end
		end

		-- Passives, allocated in the file's order (guides list them in the
		-- order you take them, so each one connects to the ones before).
		local byString = { }
		for _, node in pairs(spec.nodes) do
			if node.stringId then byString[node.stringId] = node end
		end
		-- `steps` limits allocation to the first N passives of the guide.
		local maxSteps = tonumber(req.steps)
		local stages = buildFileStages(file)
		local level = tonumber(req.level) or (stages[#stages] and stages[#stages].from) or 100
		level = math.max(1, math.min(100, level))
		local steps, pending = { }, { }
		for i, p in ipairs(file.passives or { }) do
			local id = type(p) == "string" and p or p.id
			local node = byString[id]
			local isQuest = type(id) == "string" and id:match("^QuestFlagRewardPassive") ~= nil
			if not node and isQuest then
				-- .build files list the campaign's reward passives
				-- (QuestFlagRewardPassiveTattoo3, ...) among the passives.
				-- PoB2 v0.26.0 has no such nodes (it counts quest rewards in
				-- its config instead), so keep them as guide steps only.
				t_insert(steps, { step = i, name = "Quest reward", quest = true })
			elseif not node then
				t_insert(unresolved, "passive " .. tostring(id))
			else
				-- A passive with a level range belongs to that part of the
				-- guide only (guides respec between stages).
				local inStage = type(p) ~= "table" or inInterval(p.level_interval, level)
				if inStage and (not maxSteps or i <= maxSteps) then
					if isQuestNode(node) then
						allocQuestNode(spec, node)
					else
						t_insert(pending, { node = node, weaponSet = type(p) == "table" and tonumber(p.weapon_set) or 0 })
					end
				end
				local note = type(p) == "table" and stripMarkup(p.additional_text) or nil
				local weaponSet = type(p) == "table" and tonumber(p.weapon_set) or 0
				t_insert(steps, { step = i, node = node.id, name = strip(node.dn), note = note,
					quest = isQuest or nil,
					keystone = node.type == "Keystone" or nil,
					notable = node.type == "Notable" or nil,
					ascendancy = node.ascendancyName and true or nil,
					weapon_set = weaponSet > 0 and weaponSet or nil,
					other_stage = not inStage or nil })
			end
		end
		-- A file that lists every passive of the tree (poe.ninja's exports of
		-- a character do, in no particular order) is taken as it is: its
		-- passives all at once, so nodes listed before the ones they hang off
		-- don't get PoB's own shortest paths added (passives the character
		-- never took). PoB keeps the ones that connect (or that an
		-- ascendancy lets you take unconnected) and drops the rest.
		local snapshot = false
		if #pending > 0 and not maxSteps then
			for _, entry in ipairs(pending) do
				entry.node.alloc = true
				entry.node.allocMode = entry.weaponSet or 0
				spec.allocNodes[entry.node.id] = entry.node
			end
			spec:BuildAllDependsAndPaths()
			local left = { }
			for _, entry in ipairs(pending) do
				if not spec.allocNodes[entry.node.id] then t_insert(left, entry) end
			end
			-- Nearly all of them connect: the file is the whole tree, and the
			-- few left over are passives PoB's tree data can't reach the way
			-- the game does. They are listed, not pathed to.
			snapshot = #left <= #pending * 0.1
			if not snapshot then
				-- A guide's key passives only: take them in order below, with
				-- the paths between them.
				for _, entry in ipairs(pending) do
					if spec.allocNodes[entry.node.id] then spec:DeallocSingleNode(entry.node) end
					entry.node.allocMode = 0
				end
				spec:BuildAllDependsAndPaths()
				left = pending
			end
			pending = left
		end
		-- Several passes, in case a node is listed before the one it hangs off.
		for _ = 1, snapshot and 0 or 3 do
			local left = { }
			for _, entry in ipairs(pending) do
				if not entry.node.alloc then
					if entry.node.path then
						spec.allocMode = entry.weaponSet or 0
						spec:AllocNode(entry.node)
					else
						t_insert(left, entry)
					end
				end
			end
			pending = left
			if #pending == 0 then break end
		end
		spec.allocMode = 0
		for _, entry in ipairs(pending) do
			t_insert(unresolved, "passive " .. strip(entry.node.dn or entry.node.name or "") .. " (" .. tostring(entry.node.stringId) .. ", not connected on Path of Building's tree)")
		end
		spec:AddUndoState()


		local groups = { }
		for _, sk in ipairs(file.skills or { }) do
			local entry = type(sk) == "string" and { id = sk } or sk
			if inInterval(entry.level_interval, level) then
				local active = findGem(build, entry.id)
				if not active then
					t_insert(unresolved, "gem " .. tostring(entry.id))
				else
					-- By id: several gems share a name (Parry, Shred).
					local gems = { { name = active.name, id = active.id, level = 20 } }
					for _, sup in ipairs(entry.support_skills or { }) do
						local supEntry = type(sup) == "string" and { id = sup } or sup
						if inInterval(supEntry.level_interval, level) then
							local g = findGem(build, supEntry.id)
							if g then
								t_insert(gems, { name = g.name, id = g.id, level = 20 })
							else
								t_insert(unresolved, "gem " .. tostring(supEntry.id))
							end
						end
					end
					t_insert(groups, { gems = gems })
				end
			end
		end
		if #groups > 0 then
			commands.set_skills({ groups = groups, main_group = 1 })
		end
		-- The stage's level picked the skills and gear above; the character's
		-- level itself follows the passives allocated for that stage.
		autoLevel()
		build = requireBuild()

		local itemNotes = equipGuideItems(build, file.inventory_slots, level, req.items ~= false)
		build = requireBuild()

		local result = changed(build)
		result.plan = {
			name = file.name,
			author = file.author,
			link = file.link,
			description = stripMarkup(file.description),
			level = level,
			steps_taken = maxSteps and math.min(maxSteps, #(file.passives or { })) or #(file.passives or { }),
			stages = stages,
			acts = campaignActs(build),
			steps = steps,
			items = itemNotes,
			unresolved = unresolved,
		}
		-- No level ranges and no step notes: the file is a picture of one
		-- character (poe.ninja exports these), not a guide to follow, and
		-- its passives are in no particular order.
		local notes = false
		for _, st in ipairs(steps) do
			if st.note then notes = true break end
		end
		result.plan.snapshot = (snapshot and #stages == 0 and not notes) or nil
		result.plan.character_level = build.characterLevel
		if result.plan.snapshot then
			for _, st in ipairs(steps) do
				if st.node and not build.spec.allocNodes[st.node] then st.unreached = true end
			end
		end
		return result
	end

	-- The current build as a .build file's JSON, made by PoB's own exporter.
	-- Exports the active tree, skill set and item set.
	function commands.export_build_file(req)
		local build = requireBuild()
		local exporter = require("Modules.BuildExportPoE2")
		local selection = {
			specIndex = build.treeTab.activeSpec,
			skillSetId = build.skillsTab.activeSkillSetId,
			itemSetId = build.itemsTab.activeItemSetId,
		}
		local name = (type(req.name) == "string" and req.name ~= "") and req.name or build.buildName
		local json, err = exporter.Export(build, { name = name, author = req.author, description = req.description }, selection)
		if not json then fail(err or "export failed") end
		local fileName = exporter.BuildPath(name, build.spec.treeVersion, "/"):match("([^/]+)$")
		return { json = json, file_name = fileName }
	end

	-- Unique items whose name or base contains the query, for a picker.
	-- Search every item PoB knows for a slot: uniques and base types.
	-- {query?, slot?, kind? ("unique"|"base"), limit?} -> {items, total}
	function commands.search_items(req)
		local build = requireBuild()
		waitForUniques()
		local q = tostring(req.query or ""):lower()
		local kind = req.kind
		local slot = req.slot
		if slot and not build.itemsTab.slots[slot] then
			fail("unknown slot: " .. tostring(slot))
		end
		local function fits(item)
			return not slot or build.itemsTab:IsItemValidForSlot(item, slot)
		end
		local function matches(...)
			if q == "" then return true end
			for _, text in ipairs({ ... }) do
				if text and text:lower():find(q, 1, true) then return true end
			end
			return false
		end
		local results = { }
		if kind ~= "base" then
			for name, item in pairs(main.uniqueDB.list) do
				if matches(name, item.baseName, item.type) and fits(item) then
					t_insert(results, { kind = "unique", name = item.title or name, unique = name, base = item.baseName,
						type = item.type, level = item.requirements and item.requirements.level or nil })
				end
			end
		end
		if kind ~= "unique" then
			for _, rec in ipairs(allBases(build).list) do
				local base = rec.entry.base
				if not base.hidden and matches(rec.entry.label, rec.typeName) and fits(rec.item) then
					t_insert(results, { kind = "base", name = rec.entry.label, base = rec.entry.name, base_id = rec.entry.id or rec.entry.name,
						type = rec.typeName, level = base.req and base.req.level or nil,
						implicit = base.implicit and strip(base.implicit) or nil })
				end
			end
		end
		table.sort(results, function(a, b)
			if a.kind ~= b.kind then return a.kind == "unique" end
			return a.name < b.name
		end)
		local total = #results
		local limit = tonumber(req.limit) or 200
		while #results > limit do
			table.remove(results)
		end
		return { items = results, total = total }
	end

	-- What the item filter needs from the build: each equipped item's base,
	-- its kind as PoB lists bases ("Helmet: Evasion/Energy Shield"), and
	-- every base of that same kind with its required level, so the filter can
	-- show all of them. -> {items = {{slot, name, base, rarity, kind, similar}}}
	function commands.filter_info()
		local build = requireBuild()
		local catalog = allBases(build)
		local items = { }
		for _, slotName in ipairs(GEAR_SLOTS) do
			local slot = build.itemsTab.slots[slotName]
			local item = slot and slot.selItemId and slot.selItemId ~= 0 and build.itemsTab.items[slot.selItemId] or nil
			if item and item.baseName then
				local rec = catalog.byName[item.baseName]
				local entry = {
					slot = slotName,
					name = strip(item.title or item.name or item.baseName),
					base = item.baseName,
					rarity = item.rarity,
					kind = rec and rec.typeName or nil,
				}
				if rec then
					local similar, seen = { }, { }
					for _, other in ipairs(build.data.itemBaseLists[rec.typeName] or { }) do
						if not other.base.hidden and not seen[other.name] then
							seen[other.name] = true
							t_insert(similar, { name = other.name, level = other.base.req and other.base.req.level or 0 })
						end
					end
					table.sort(similar, function(a, b)
						if a.level ~= b.level then return a.level > b.level end
						return a.name < b.name
					end)
					entry.similar = similar
				end
				t_insert(items, entry)
			end
		end
		return { items = items }
	end

	function commands.search_uniques(req)
		local build = requireBuild()
		waitForUniques()
		local q = tostring(req.query or ""):lower()
		local results = { }
		for name, item in pairs(main.uniqueDB.list) do
			local base = item.baseName or ""
			if q == "" or name:lower():find(q, 1, true) or base:lower():find(q, 1, true) then
				local slot = item.GetPrimarySlot and item:GetPrimarySlot() or nil
				if not req.slot or (build.itemsTab.slots[req.slot] and build.itemsTab:IsItemValidForSlot(item, req.slot)) then
					t_insert(results, { name = name, base = base, type = item.type, slot = slot })
				end
			end
		end
		table.sort(results, function(a, b) return a.name < b.name end)
		local limit = tonumber(req.limit) or 50
		while #results > limit do
			table.remove(results)
		end
		return { items = results }
	end

	---------------------------------------------------------------------------
	-- Gem details: PoB's own gem tooltip as lines, and what the gem changes
	---------------------------------------------------------------------------

	local gemTooltip = LoadModule("Classes/GemTooltip")

	local LINE_KINDS = {
		{ colorCodes.GEMDESCRIPTION, "description" },
		{ colorCodes.GEMINFO, "info" },
		{ colorCodes.UNSUPPORTED, "unsupported" },
		{ colorCodes.MAGIC, "stat" },
		{ colorCodes.GEM, "title" },
		{ colorCodes.NEGATIVE, "warning" },
		{ colorCodes.WARNING, "warning" },
		{ "^x7F7F7F", "muted" },
	}
	local function lineKind(text)
		local head = text:match("^%s*(%^x%x%x%x%x%x%x)") or text:match("^%s*(%^%d)")
		if head then
			for _, k in ipairs(LINE_KINDS) do
				if k[1] and head:upper() == k[1]:upper() then return k[2] end
			end
		end
		return "text"
	end

	-- A gem of the build ({group, gem}, 1-based) or any gem by name.
	local function gemInstanceFor(build, req)
		if req.group then
			local group = build.skillsTab.socketGroupList[tonumber(req.group) or 0]
			local gem = group and group.gemList[tonumber(req.gem) or 0]
			if not gem or not gem.gemData then
				fail("no gem " .. tostring(req.gem) .. " in skill group " .. tostring(req.group))
			end
			return gem
		end
		local name = req.name
		for _, gem in pairs(build.data.gems) do
			local effect = gem.grantedEffect
			if gem.name == name and not (effect and (effect.fromItem or effect.fromTree)) then
				local level = tonumber(req.level) or (effect.support and 1) or 1
				return { nameSpec = gem.name, level = level, quality = tonumber(req.quality) or 0,
					count = 1, enabled = true, gemData = gem }
			end
		end
		fail("unknown gem: " .. tostring(name))
	end

	-- {name, type, tags, support, level, lines:[{text, kind}], changes, deltas}
	-- `changes`/`deltas` (gems in the build only) compare the build without
	-- the gem to the build with it.
	function commands.gem_details(req)
		local build = requireBuild()
		local gem = gemInstanceFor(build, req)
		local effect = gem.gemData.grantedEffect
		local lines = { }
		local tooltip = {
			AddLine = function(_, _, text)
				if type(text) ~= "string" then return end
				for part in (text .. "\n"):gmatch("([^\n]*)\n") do
					local clean = strip(part)
					if clean and clean:match("%S") then
						-- PoB appends "(Not supported in PoB yet)" to stats its
						-- calculations leave out; the app shows its own badge.
						local kind = lineKind(part)
						local unsupported = clean:find("%(Not supported in PoB yet%)") ~= nil
						clean = clean:gsub("%s*%(Not supported in PoB yet%)", "")
						t_insert(lines, { text = clean:gsub("^%s+", ""), kind = unsupported and "unsupported" or kind })
					end
				end
			end,
			AddSeparator = function()
				if lines[#lines] and lines[#lines].kind ~= "separator" then
					t_insert(lines, { kind = "separator" })
				end
			end,
			AddBuildPlannerNote = function() end,
		}
		local ok, err = pcall(gemTooltip.AddGemTooltip, tooltip, build, gem, { })
		if not ok and #lines == 0 then
			fail("PoB couldn't describe this gem: " .. tostring(err))
		end
		-- The first two lines are the name and gem type, shown separately.
		if lines[1] and lines[1].kind == "title" then table.remove(lines, 1) end
		if lines[1] and lines[1].kind == "info" and lines[1].text == gem.gemData.gemType then table.remove(lines, 1) end
		while lines[1] and lines[1].kind == "separator" do table.remove(lines, 1) end
		local result = {
			name = gem.gemData.name,
			type = gem.gemData.gemType,
			tags = gem.gemData.tagString,
			support = effect.support and true or false,
			level = gem.level,
			max_level = gem.gemData.naturalMaxLevel,
			lines = lines,
		}
		if req.group then
			local calcFunc, calcBase = build.calcsTab:GetMiscCalculator(build)
			if calcFunc then
				local wasEnabled = gem.enabled ~= false
				gem.enabled = not wasEnabled
				local okCalc, other = pcall(calcFunc, { })
				gem.enabled = wasEnabled
				if okCalc and other then
					if wasEnabled then
						result.changes, result.deltas = compareOutputs(build, other, calcBase, "")
					else
						result.changes, result.deltas = compareOutputs(build, calcBase, other, "")
					end
					result.enabled = wasEnabled
				end
			end
		end
		return result
	end

	---------------------------------------------------------------------------
	-- Crafting: rare and magic items from a base, with mods from PoB's mod
	-- pool for that base (the same list as PoB's crafting dropdowns)
	---------------------------------------------------------------------------

	local magicOnly

	local function craftRecord(build, baseId)
		local rec = allBases(build).byId[baseId or ""]
		if not rec then
			fail("unknown base type: " .. tostring(baseId))
		end
		return rec
	end

	-- PoB's dropdown label for a series of tiers: numbers become "#".
	local function seriesLabel(text)
		return (text:gsub("%(%-?[%d%.]+%-%-?[%d%.]+%)", "#"):gsub("%-?%d+%.?%d*", "#"))
	end

	-- {base, item_level_max, max_prefixes, max_suffixes, prefixes, suffixes}
	-- Each list holds series of tiers: {key, label, group, tags, tiers:
	-- [{mod_id, tier (1 = best), affix, level, lines}]}.
	function commands.craft_options(req)
		local build = requireBuild()
		local rec = craftRecord(build, req.base_id)
		local item = rec.item
		if not item.affixes then
			fail("PoB has no modifiers for " .. rec.entry.name)
		end
		local lists = { Prefix = { }, Suffix = { } }
		local byKey = { }
		for modId, mod in pairs(item.affixes) do
			if lists[mod.type] and item:GetModSpawnWeight(mod) > 0 then
				local key = mod.type .. ":" .. table.concat(mod.statOrder or { }, ",")
				local series = byKey[key]
				if not series then
					series = { key = key, group = mod.group, tags = mod.modTags, order = (mod.statOrder or { })[1] or 0, tiers = { } }
					byKey[key] = series
					t_insert(lists[mod.type], series)
				end
				local modLines = { }
				for i = 1, #mod do t_insert(modLines, mod[i]) end
				t_insert(series.tiers, { mod_id = modId, affix = mod.affix, level = mod.level or 1, lines = modLines })
			end
		end
		for _, list in pairs(lists) do
			for _, series in ipairs(list) do
				table.sort(series.tiers, function(a, b) return a.level > b.level end)
				for i, tier in ipairs(series.tiers) do tier.tier = i end
				series.label = seriesLabel(table.concat(series.tiers[1].lines, " / "))
			end
			table.sort(list, function(a, b)
				if a.order ~= b.order then return a.order < b.order end
				return a.label < b.label
			end)
			for _, series in ipairs(list) do series.order = nil end
		end
		return {
			base = rec.entry.name,
			base_id = rec.entry.id or rec.entry.name,
			type = rec.typeName,
			implicit = rec.entry.base.implicit and strip(rec.entry.base.implicit) or nil,
			magic_only = magicOnly(rec.entry.base),
			max_prefixes = magicOnly(rec.entry.base) and 1 or 3,
			max_suffixes = magicOnly(rec.entry.base) and 1 or 3,
			prefixes = lists.Prefix,
			suffixes = lists.Suffix,
		}
	end

	magicOnly = function(base)
		return (base.flask or base.type == "Charm" or (base.type == "Jewel" and base.subType == "Charm")) and true or false
	end

	local function clampRange(v)
		v = tonumber(v) or 0.5
		return math.max(0, math.min(1, v))
	end

	-- A crafted item from {base_id, rarity, title?, item_level?, quality?,
	-- prefixes: [{mod_id, range}], suffixes: [...]}.
	craftItem = function(build, spec)
		if type(spec) ~= "table" then fail("craft needs the item's settings") end
		local rec = craftRecord(build, spec.base_id)
		local item = makeBaseItem(rec.entry)
		-- Flasks and charms can't be rare (as in game and PoB's crafter).
		local magic = spec.rarity == "MAGIC" or magicOnly(rec.entry.base)
		item.rarity = magic and "MAGIC" or "RARE"
		item.crafted = true
		if not magic then
			local title = type(spec.title) == "string" and spec.title:match("^%s*(.-)%s*$") or ""
			item.title = title ~= "" and title or "Planner Craft"
		end
		if tonumber(spec.item_level) then
			item.itemLevel = math.max(1, math.min(100, math.floor(tonumber(spec.item_level))))
		end
		if item.quality and tonumber(spec.quality) then
			item.quality = math.max(0, math.min(20, math.floor(tonumber(spec.quality))))
		end
		local limit = magic and 1 or 3
		for _, kind in ipairs({ "prefixes", "suffixes" }) do
			item[kind] = { }
			for _, a in ipairs(spec[kind] or { }) do
				local mod = rec.item.affixes and rec.item.affixes[a.mod_id or ""]
				if mod and #item[kind] < limit then
					t_insert(item[kind], { modId = a.mod_id, range = clampRange(a.range) })
				end
			end
		end
		local crafted = new("Item"):Item(item:BuildRaw())
		crafted:Craft()
		return crafted
	end

	craftSpecOf = function(build, item)
		local plain = item.rarity == "NORMAL"
		if not plain and (not item.crafted or not item.prefixes) then return nil end
		local rec = allBases(build).byName[item.baseName or ""]
		if not rec then return nil end
		local spec = {
			base_id = rec.entry.id or rec.entry.name,
			rarity = plain and "RARE" or item.rarity,
			title = item.rarity == "RARE" and item.title or nil,
			item_level = item.itemLevel,
			quality = item.quality,
			prefixes = { },
			suffixes = { },
		}
		for _, kind in ipairs({ "prefixes", "suffixes" }) do
			for _, a in ipairs(item[kind] or { }) do
				if a.modId and a.modId ~= "None" then
					t_insert(spec[kind], { mod_id = a.modId, range = type(a.range) == "table" and a.range[1] or a.range or 0.5 })
				end
			end
		end
		return spec
	end

	-- Mod text as a template: "+(10-19) to maximum Life" and
	-- "# to maximum Life" both become "# to maximum life".
	local function modTemplate(text)
		local out = text:lower():gsub("%(local%)", "")
		out = out:gsub("%(%-?[%d%.]+%-%-?[%d%.]+%)", "#"):gsub("%-?%d+%.?%d*", "#"):gsub("[%+%-]#", "#")
		return (out:gsub("%s+", " "):match("^%s*(.-)%s*$"))
	end

	-- A guide's gear note: the base type on its first line, then a
	-- numbered "Stat Priority" list (the format Maxroll's planner writes).
	local function parseGearNote(note)
		if type(note) ~= "string" then return nil, { } end
		local base, priorities, section = nil, { }, nil
		for line in (note .. "\n"):gmatch("([^\n]*)\n") do
			local text = line:match("^%s*(.-)%s*$")
			if text:lower() == "stat priority" then
				section = "priority"
			elseif text ~= "" and not text:match("^%-+$") and not text:match("^%d+%.") then
				-- The first other line names the base; any later one ends the list.
				if not base and not section then
					base = text:gsub("%s*%b()$", "")
				end
				section = nil
			end
			local entry = text:match("^%d+%.%s*(.+)$")
			if section == "priority" and entry then t_insert(priorities, entry) end
		end
		return base, priorities
	end

	-- Picks mods for a guide's stat priorities from the base's mod pool:
	-- the best tier an item level 82 item can roll, at a middle roll, up to
	-- the prefix and suffix limits, one mod per mod group.
	local GUIDE_ITEM_LEVEL = 82
	local function guideCraft(rec, priorities)
		local pool = { }
		for modId, mod in pairs(rec.item.affixes or { }) do
			if (mod.type == "Prefix" or mod.type == "Suffix") and rec.item:GetModSpawnWeight(mod) > 0 then
				local templates = { }
				for i = 1, #mod do templates[modTemplate(mod[i])] = true end
				t_insert(pool, { id = modId, mod = mod, templates = templates })
			end
		end
		local magic = magicOnly(rec.entry.base)
		local limit = magic and 1 or 3
		local spec = { base_id = rec.entry.id or rec.entry.name, rarity = magic and "MAGIC" or "RARE", title = "Guide Recommended",
			item_level = GUIDE_ITEM_LEVEL, prefixes = { }, suffixes = { } }
		local groups, matched, missed = { }, { }, { }
		for _, line in ipairs(priorities) do
			local want = modTemplate(line)
			local best
			for _, cand in ipairs(pool) do
				local mod = cand.mod
				local kind = mod.type == "Prefix" and "prefixes" or "suffixes"
				if cand.templates[want] and not groups[mod.group or cand.id] and #spec[kind] < limit then
					local level = mod.level or 1
					local fits = level <= GUIDE_ITEM_LEVEL
					-- Prefer single-line mods, then tiers the item can roll, then the highest of those.
					local score = (#mod == 1 and 4 or 0) + (fits and 2 or 0)
					if not best or score > best.score or (score == best.score and (fits and level > best.level or not fits and level < best.level)) then
						best = { cand = cand, kind = kind, score = score, level = level }
					end
				end
			end
			if best then
				groups[best.cand.mod.group or best.cand.id] = true
				t_insert(spec[best.kind], { mod_id = best.cand.id, range = 0.5 })
				t_insert(matched, line)
			else
				t_insert(missed, line)
			end
		end
		return spec, matched, missed
	end

	-- Equips a .build file's gear: uniques by name, and for other slots a
	-- "Guide Recommended" craft of the noted base with the noted stat
	-- priorities. Returns the gear notes with what was equipped.
	equipGuideItems = function(build, slots, level, equip)
		local itemsTab = build.itemsTab
		local bySlot = { }
		for pobSlot, mapping in pairs((build.data and build.data.buildFileInventorySlotMap) or data.buildFileInventorySlotMap or { }) do
			bySlot[mapping.id .. ":" .. tostring(mapping.slot_x or 0)] = pobSlot
		end
		local used, notes, any = { }, { }, false
		for _, slot in ipairs(type(slots) == "table" and slots or { }) do
			if type(slot) == "table" and inInterval(slot.level_interval, level) then
				local note = stripMarkup(slot.additional_text)
				local entry = { slot = slot.inventory_id, unique = slot.unique_name, note = note }
				t_insert(notes, entry)
				local item
				if equip and type(slot.unique_name) == "string" then
					waitForUniques()
					-- PoB keys uniques as "Name, Base"; .build files give the name.
					local u = main.uniqueDB.list[slot.unique_name]
					if not u then
						for _, cand in pairs(main.uniqueDB.list) do
							if cand.title == slot.unique_name then u = cand break end
						end
					end
					if u then
						item = new("Item"):Item(u.raw)
						entry.kind = "unique"
					else
						entry.problem = "PoB doesn't know this unique"
					end
				elseif equip then
					local baseName, priorities = parseGearNote(note)
					local rec = baseName and allBases(build).byName[baseName]
					if rec then
						local spec, matched, missed = guideCraft(rec, priorities)
						item = craftItem(build, spec)
						entry.kind = "recommended"
						entry.base = rec.entry.name
						entry.matched = matched
						entry.missed = missed
					elseif baseName then
						entry.problem = "unknown base type: " .. baseName
					end
				end
				if item and item.base then
					local slotName = bySlot[tostring(slot.inventory_id) .. ":" .. tostring(slot.slot_x or 0)]
					if not slotName or used[slotName] or not itemsTab.slots[slotName] or not itemsTab:IsItemValidForSlot(item, slotName) then
						slotName = nil
						for _, name in ipairs(GEAR_SLOTS) do
							if not used[name] and itemsTab.slots[name] and slotUnlocked(build, name) and itemsTab:IsItemValidForSlot(item, name) then
								slotName = name
								break
							end
						end
					end
					if slotName then
						used[slotName] = true
						removeFromSlot(build, slotName)
						itemsTab:AddItem(item, true)
						itemsTab.slots[slotName]:SetSelItemId(item.id)
						entry.equipped = slotName
						any = true
					else
						entry.problem = "no free slot for " .. tostring(item.baseName)
					end
				end
			end
		end
		if any then
			itemsTab:PopulateSlots()
			itemsTab:AddUndoState()
			recalc(build)
		end
		return notes
	end

	-- The crafted item's text and lines, what it changes compared to what
	-- the slot holds now, and what each of its mods adds on its own.
	function commands.craft_preview(req)
		local build = requireBuild()
		local slotName = req.slot
		if slotName and not build.itemsTab.slots[slotName] then
			fail("unknown slot: " .. tostring(slotName))
		end
		local spec = req.craft
		local item = craftItem(build, spec)
		local result = {
			name = strip(item.title or item.name),
			text = item:BuildRaw(),
			lines = itemLines(item),
			level_req = item.requirements and item.requirements.level or nil,
			mods = { },
		}
		local calcFunc, calcBase = build.calcsTab:GetMiscCalculator(build)
		if not (calcFunc and slotName and not offWeaponSet(slotName)) then
			return result
		end
		if not build.itemsTab:IsItemValidForSlot(item, slotName) then
			result.invalid = (item.baseName or "This item") .. " can't go in " .. slotName
			return result
		end
		local ok, withItem = pcall(calcFunc, { repSlotName = slotName, repItem = item })
		if not ok or not withItem then return result end
		result.changes, result.deltas = compareOutputs(build, calcBase, withItem, "")
		for _, kind in ipairs({ "prefixes", "suffixes" }) do
			for i, a in ipairs(spec[kind] or { }) do
				local without = copyTable(spec, true)
				without[kind] = { }
				for j, b in ipairs(spec[kind]) do
					if j ~= i then t_insert(without[kind], b) end
				end
				local okItem, other = pcall(craftItem, build, without)
				local okCalc, out = false, nil
				if okItem then
					okCalc, out = pcall(calcFunc, { repSlotName = slotName, repItem = other })
				end
				local entry = { kind = kind, index = i, mod_id = a.mod_id }
				if okCalc and out then
					entry.changes, entry.deltas = compareOutputs(build, out, withItem, "")
				end
				t_insert(result.mods, entry)
			end
		end
		return result
	end

	---------------------------------------------------------------------------
	-- Configuration: PoB's config options (quest rewards and so on)
	---------------------------------------------------------------------------

	local function configVars()
		return require("Modules.ConfigOptions")
	end

	local function configValue(build, varData)
		local input = build.configTab.input
		local v = input[varData.var]
		if v == nil then
			v = build.configTab:GetDefaultState(varData.var, type(v))
			if v == nil and varData.type == "list" then v = varData.list[varData.defaultIndex or 1].val end
			if v == nil and varData.type == "check" then v = varData.defaultState or false end
		end
		return v
	end

	-- The options of one config section (default "Quest Rewards"):
	-- [{var, label, type ("check"|"list"|...), tooltip, value, list?}]
	-- Newer PoB2 (dev after v0.26.0) has no Quest Rewards config section: in
	-- PoE2 1.0 the campaign's permanent rewards are free passive nodes on the
	-- tree (stringId QuestFlagRewardPassive*), some with a choice of rewards.
	-- They are listed in the same shape as the old options, with var
	-- "questnode:<node id>": a tick for a fixed reward, a list ("None" or
	-- the chosen option's effect id) for a choice.
	local QUEST_PREFIX = "questnode:"
	local function questNodes(build)
		local list = { }
		for id, node in pairs(build.spec.tree.nodes) do
			if isQuestNode(node) then
				t_insert(list, build.spec.tree.nodes[id])
			end
		end
		table.sort(list, function(a, b) return a.id < b.id end)
		return list
	end

	local function questNodeOptions(build)
		local spec = build.spec
		local options = { }
		for _, treeNode in ipairs(questNodes(build)) do
			local id = treeNode.id
			local alloc = spec.allocNodes[id] ~= nil
			local entry = { var = QUEST_PREFIX .. id, label = strip(treeNode.name) }
			if treeNode.isMultipleChoiceVariant and treeNode.options then
				entry.type = "list"
				entry.list = { { label = "None", value = "None" } }
				local tip = { "Quest reward passive" }
				for _, option in ipairs(treeNode.options) do
					local lines = { }
					for _, line in ipairs(option.stats or option.sd or { }) do t_insert(lines, strip(line)) end
					t_insert(entry.list, {
						label = strip(option.name) .. ": " .. table.concat(lines, ", "),
						value = tostring(option.effectId),
					})
					t_insert(tip, strip(option.name) .. ": " .. table.concat(lines, ", "))
				end
				entry.tooltip = table.concat(tip, "\n")
				local override = spec.hashOverrides[id]
				entry.value = alloc and tostring(override and override.variantEffectId or treeNode.options[1].effectId) or "None"
			else
				entry.type = "check"
				local tip = { "Quest reward passive" }
				for _, line in ipairs(treeNode.stats or { }) do t_insert(tip, strip(line)) end
				entry.tooltip = table.concat(tip, "\n")
				entry.value = alloc
			end
			t_insert(options, entry)
		end
		return options
	end

	local function setQuestNode(build, name, value)
		local spec = build.spec
		local id = tonumber(name:sub(#QUEST_PREFIX + 1))
		local treeNode = id and spec.tree.nodes[id]
		if not treeNode or not isQuestNode(treeNode) then fail("unknown quest reward: " .. tostring(name)) end
		local want = value ~= false and value ~= "None" and value ~= nil
		if not want then
			if spec.nodes[id].alloc then deallocQuestNode(spec, treeNode) end
			return
		end
		local effectId
		if treeNode.isMultipleChoiceVariant then
			effectId = tonumber(value)
			local ok = false
			for _, option in ipairs(treeNode.options or { }) do
				if option.effectId == effectId then ok = true end
			end
			if not ok then fail("not an option for " .. strip(treeNode.name) .. ": " .. tostring(value)) end
		end
		allocQuestNode(spec, treeNode, effectId)
	end

	function commands.config_options(req)
		local build = requireBuild()
		local want = req.section or "Quest Rewards"
		local section
		local options = { }
		for _, varData in ipairs(configVars()) do
			if varData.section then
				section = varData.section
			elseif section == want and varData.var then
				local entry = {
					var = varData.var,
					label = strip(varData.label),
					type = varData.type,
					tooltip = varData.tooltip and type(varData.tooltip) == "string" and strip(varData.tooltip) or nil,
					value = configValue(build, varData),
				}
				if varData.type == "list" then
					entry.list = { }
					for _, item in ipairs(varData.list or { }) do
						t_insert(entry.list, { label = strip(item.label), value = item.val })
					end
				end
				t_insert(options, entry)
			end
		end
		if want == "Quest Rewards" and #options == 0 then
			return { section = want, options = questNodeOptions(build), quest_passives = true }
		end
		return { section = want, options = options }
	end

	-- Sets config options ({var, value}, or {values: {var: value}}) and
	-- recalculates once.
	local function setConfigValue(build, name, value)
		if type(name) == "string" and name:sub(1, #QUEST_PREFIX) == QUEST_PREFIX then
			return setQuestNode(build, name, value)
		end
		local varData
		for _, v in ipairs(configVars()) do
			if v.var and v.var == name then varData = v break end
		end
		if not varData then fail("unknown config option: " .. tostring(name)) end
		if varData.type == "check" then
			value = value == true
		elseif varData.type == "list" then
			local found = false
			for _, item in ipairs(varData.list or { }) do
				if item.val == value then found = true end
			end
			if not found then fail("not an option for " .. strip(varData.label) .. ": " .. tostring(value)) end
		elseif varData.type == "count" or varData.type == "integer" or varData.type == "countAllowZero" or varData.type == "float" then
			value = tonumber(value)
		end
		build.configTab.input[varData.var] = value
		local control = build.configTab.varControls and build.configTab.varControls[varData.var]
		if control then
			if varData.type == "check" then control.state = value
			elseif varData.type == "list" and control.SelByValue then pcall(control.SelByValue, control, value, "val") end
		end
	end

	function commands.set_config(req)
		local build = requireBuild()
		if type(req.values) == "table" then
			for name, value in pairs(req.values) do
				setConfigValue(build, name, value)
			end
		else
			setConfigValue(build, req.var, req.value)
		end
		build.spec:BuildAllDependsAndPaths()
		build.configTab:BuildModList()
		recalc(build)
		return changed(build)
	end
end

# §5043. Copy and paste an edit

2026-12-26. Copy edit, under the editor's More, keeps the open photo's
edit (its JSON, `Engine::copy_edit`) and the modules it sets
(`applied_modules`, against that photo's fresh open). Once an edit is
copied, Paste joins Share in the gallery's bar while photos are chosen:
a list of the copied modules, in the develop's order, each with its
summary, all ticked but Crop and Heal, and All. Paste opens each chosen
photo in turn and sets those modules from the copied edit
(`Engine::paste_edit`, through `layout::transfer`, §5039), recorded as
one step ("Pasted Light, Curve") and saved, nothing developed; the
photo gets its edited dot. A photo the paste does not change records
nothing.

Decision: Heal is off by default as Crop is, since its patches sit
where the first photo's dust was; the brief named Crop alone. A module
pasted is set whole, as on the photo it came from; a module not ticked
is left as the photo has it. The copy lives as long as the app does,
not across starts.

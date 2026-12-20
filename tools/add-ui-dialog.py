#!/usr/bin/env python3
"""Registers a dialog/fragment in `UI` (core/ui.rs): a field `ui.<field>` and its creation in `UI::init`.

usage: tools/add-ui-dialog.py <field> <module path under crate::ui> <Type> [--new 'expr']
  e.g. tools/add-ui-dialog.py picker dialogs::color_picker ColorPicker
The type must have `Type::new()` (or give --new with a custom constructor expression).
"""
import re, sys
args = sys.argv[1:]
new = None
if '--new' in args:
    i = args.index('--new'); new = args[i + 1]; del args[i:i + 2]
field, mod, ty = args
f = 'mindustry/core/src/core/ui.rs'
s = open(f).read()
path = f'crate::ui::{mod}::{ty}'
if f'pub {field}:' in s:
    sys.exit(f'{field} already registered')
s = s.replace('    pub menu_group:', f'    pub {field}: std::cell::RefCell<Option<Rc<{path}>>>,\n    pub menu_group:', 1)
ctor = new or f'{path}::new()'
s = s.replace('\n        let group = Core::scene().root();', f'        *self.{field}.borrow_mut() = Some(Rc::new({ctor}));\n\n        let group = Core::scene().root();', 1)
open(f, 'w').write(s)
print('ok', field)

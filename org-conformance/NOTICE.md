# Org test source notices

Modified 2026-12-19: translated selected Emacs Lisp tests into native Rust
tests. Adapted fragment and editor examples to whole documents, converted
positions and added boundary checks.
This crate and its tests are licensed under [GPL-3.0-or-later](COPYING).

| Upstream source at [`release_9.8.13`](https://github.com/bzg/org-mode/commit/e24d7f830679bdedc4f00757753f02ae6aca87be) | Copyright |
| --- | --- |
| [test-org-element.el](https://github.com/bzg/org-mode/blob/release_9.8.13/testing/lisp/test-org-element.el) | Copyright (C) 2012-2015, 2019 Nicolas Goaziou |
| [test-ob.el](https://github.com/bzg/org-mode/blob/release_9.8.13/testing/lisp/test-ob.el) | Copyright (c) 2010-2015, 2019 Eric Schulte |
| [test-oc.el](https://github.com/bzg/org-mode/blob/release_9.8.13/testing/lisp/test-oc.el) | Copyright (C) 2021 Nicolas Goaziou |
| [test-ol.el](https://github.com/bzg/org-mode/blob/release_9.8.13/testing/lisp/test-ol.el) | Copyright (C) 2019 Nicolas Goaziou |
| [test-org-lint.el](https://github.com/bzg/org-mode/blob/release_9.8.13/testing/lisp/test-org-lint.el) | Copyright (C) 2016, 2019 Nicolas Goaziou |
| [test-org-list.el](https://github.com/bzg/org-mode/blob/release_9.8.13/testing/lisp/test-org-list.el) | Copyright (C) 2012, 2013, 2014, 2018, 2019 Nicolas Goaziou |
| [test-org-macro.el](https://github.com/bzg/org-mode/blob/release_9.8.13/testing/lisp/test-org-macro.el) | Copyright (C) 2013, 2014, 2019 Nicolas Goaziou |
| [test-org-src.el](https://github.com/bzg/org-mode/blob/release_9.8.13/testing/lisp/test-org-src.el) | Copyright (C) 2012-2015, 2019 Le Wang |
| [test-org-table.el](https://github.com/bzg/org-mode/blob/release_9.8.13/testing/lisp/test-org-table.el) | Copyright (c) David Maus |
| [test-org.el](https://github.com/bzg/org-mode/blob/release_9.8.13/testing/lisp/test-org.el) | Copyright (c) David Maus |
| [test-ox.el](https://github.com/bzg/org-mode/blob/release_9.8.13/testing/lisp/test-ox.el) | Copyright (C) 2012-2016, 2019 Nicolas Goaziou |

The three `get-src-block-info` cases use the [source block from normal.org](https://github.com/bzg/org-mode/blob/release_9.8.13/testing/examples/normal.org#L15-L18).

This program is free software; you can redistribute it and/or modify
it under the terms of the GNU General Public License as published by
the Free Software Foundation, either version 3 of the License, or
(at your option) any later version.

This program is distributed in the hope that it will be useful,
but WITHOUT ANY WARRANTY; without even the implied warranty of
MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
GNU General Public License for more details.

You should have received a copy of the GNU General Public License
along with this program. If not, see <https://www.gnu.org/licenses/>.

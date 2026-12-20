;;; export-test.el --- Tests for the Org parse exporter -*- lexical-binding: t; -*-
;; SPDX-License-Identifier: GPL-3.0-or-later

(require 'ert)
(require 'org-dft-export "export")

(defun org-dft-test--tree (text)
  (let ((tree (json-parse-string (org-dft-export text) :object-type 'plist)))
    (should (equal (plist-get tree :root) 0))
    tree))

(defun org-dft-test--nodes (text)
  (plist-get (org-dft-test--tree text) :nodes))

(defun org-dft-test--prop (node key)
  (aref (seq-find (lambda (pair) (equal (aref pair 0) key))
                  (plist-get node :props)) 1))

(ert-deftest org-dft-export-document ()
  (let* ((tree (org-dft-test--tree "* TODO /Café/ :errands:\nBuy milk.\n"))
         (nodes (plist-get tree :nodes))
         (root (aref nodes 0))
         (headline (aref nodes 1)))
    (should (equal (plist-get tree :shared) []))
    (should (equal (mapcar (lambda (n) (plist-get n :kind)) nodes)
                   '("org-data" "headline" "italic" "plain-text"
                     "section" "paragraph" "plain-text")))
    (should (equal (org-dft-test--prop root ":end") 35))
    (should (equal (org-dft-test--prop root ":buffer") '(:opaque "buffer")))
    (should (equal (org-dft-test--prop root ":parent") :null))
    (should (equal (org-dft-test--prop headline ":parent") '(:ref 0)))
    (should (equal (org-dft-test--prop headline ":todo-type") '(:sym "todo")))
    (should (equal (org-dft-test--prop headline ":tags") ["errands"]))
    (should (equal (org-dft-test--prop headline ":title") [(:ref 2)]))
    (should (equal (plist-get headline :children) [4]))
    (should (equal (aref nodes 3)
                   '(:id 3 :kind "plain-text" :text "Café"
                     :props [[":parent" (:ref 2)]] :children [])))))

(ert-deftest org-dft-export-empty-titles ()
  (let ((nodes (org-dft-test--nodes "* TODO\n* :one:\n* :two:")))
    (should (equal (org-dft-test--prop (aref nodes 1) ":title") :null))
    (should (equal (org-dft-test--prop (aref nodes 2) ":raw-value") ""))
    (should (equal (org-dft-test--prop (aref nodes 2) ":title") [(:ref 3)]))
    (should (equal (org-dft-test--prop (aref nodes 4) ":title") [(:ref 5)]))
    (should (equal (plist-get (aref nodes 3) :text) ""))))

(ert-deftest org-dft-export-property-only-timestamps ()
  (let ((nodes (org-dft-test--nodes "* A\nSCHEDULED: <2024-01-01 Mon>")))
    (dolist (id '(1 5))
      (let* ((ref (org-dft-test--prop (aref nodes id) ":scheduled"))
             (stamp (aref nodes (plist-get ref :ref))))
        (should (equal (plist-get stamp :kind) "timestamp"))
        (should (equal (org-dft-test--prop stamp ":begin") 16))))))

(ert-deftest org-dft-export-caption-and-dotted-pair ()
  (let* ((tree (org-dft-test--tree
                "#+CAPTION[small]: /big/\n#+begin_src sh -n 12\nhi\n#+end_src"))
         (nodes (plist-get tree :nodes))
         (block (aref nodes 2)))
    (should (equal (plist-get tree :shared) [[(:ref 3)]]))
    (should (equal (org-dft-test--prop block ":caption") [[(:shared 0) (:ref 5)]]))
    (should (equal (org-dft-test--prop (aref nodes 3) ":parent") '(:shared 0)))
    (should (equal (org-dft-test--prop (aref nodes 5) ":parent") [(:ref 5)]))
    (should (equal (org-dft-test--prop block ":number-lines")
                   '(:cons [(:sym "new") 11])))))

(ert-deftest org-dft-export-short-caption-without-main-caption ()
  (let* ((nodes (org-dft-test--nodes "#+CAPTION[~alpha~]:\nx\n"))
         (code (aref nodes 3)))
    (should (equal (org-dft-test--prop (aref nodes 2) ":caption")
                   [[:null (:ref 3)]]))
    (should (equal (plist-get code :kind) "code"))
    (should (equal (org-dft-test--prop code ":value") "alpha"))))

(ert-deftest org-dft-export-shared-list-structure ()
  (let* ((tree (org-dft-test--tree "- x\n- y\n- z\n"))
         (nodes (plist-get tree :nodes)))
    (should (equal (plist-get tree :shared)
                   [[[1 0 "- " :null :null :null 5]
                     [5 0 "- " :null :null :null 9]
                     [9 0 "- " :null :null :null 13]]
                    [(:sym ":tag")]]))
    (dolist (id '(2 3 6 9))
      (should (equal (org-dft-test--prop (aref nodes id) ":structure") '(:shared 0))))
    (dolist (id '(3 6 9))
      (should (equal (org-dft-test--prop (aref nodes id) ":secondary") '(:shared 1))))))

(ert-deftest org-dft-export-equal-but-distinct-arrays-stay-inline ()
  (let ((nodes (org-dft-test--nodes "* A :same:\n* B :same:\n")))
    (dolist (id '(1 3))
      (should (equal (org-dft-test--prop (aref nodes id) ":tags") ["same"])))))

(ert-deftest org-dft-export-deep-list ()
  (let* ((text (mapconcat (lambda (i) (concat (make-string (* 2 i) ?\s) "- x\n"))
                          (number-sequence 0 89)))
         (nodes (org-dft-test--nodes text)))
    ;; Root and section, then one list, item, paragraph and text per level.
    (should (= (length nodes) 362))
    (should (equal (plist-get (aref nodes 3) :children) [4 6]))
    (should (equal (org-dft-test--prop (aref nodes 361) ":parent") '(:ref 360)))
    (should (equal (plist-get (aref nodes 361) :text) "x\n"))))

(ert-deftest org-dft-export-deep-citation-suffixes ()
  (let* ((text (concat (string-join (make-list 35 "*[cite:@a "))
                       "z" (string-join (make-list 35 "]*"))))
         (nodes (org-dft-test--nodes text)))
    ;; Each suffix leads to the next bold citation via a property reference.
    (should (= (length nodes) 143))
    (should (equal (org-dft-test--prop (aref nodes 5) ":suffix") [(:ref 6) (:ref 7)]))
    (should (equal (org-dft-test--prop (aref nodes 141) ":suffix") [(:ref 142)]))
    (should (equal (plist-get (aref nodes 142) :text) " z"))))

(ert-deftest org-dft-export-wide-caption ()
  (let* ((caption (string-join (make-list 100 "/a/") " "))
         (tree (org-dft-test--tree (concat "#+CAPTION: " caption "\nData")))
         (nodes (plist-get tree :nodes))
         (shared (plist-get tree :shared)))
    (should (equal (org-dft-test--prop (aref nodes 2) ":caption") [[(:shared 0)]]))
    (should (= (length shared) 1))
    (should (= (length (aref shared 0)) 100))
    (dotimes (i 100)
      (let ((id (+ 3 (* 2 i))))
        (should (equal (aref (aref shared 0) i) (list :ref id)))
        (should (equal (org-dft-test--prop (aref nodes id) ":parent") '(:shared 0)))))))

(ert-deftest org-dft-export-deep-headlines-by-default ()
  (let* ((nodes (org-dft-test--nodes "*************** Deep\n"))
         (headline (aref nodes 1)))
    (should (equal (plist-get headline :kind) "headline"))
    (should (equal (org-dft-test--prop headline ":level") 15))
    (should (equal (org-dft-test--prop headline ":true-level") 15))))

(ert-deftest org-dft-export-buffer-settings ()
  (let* ((text "#+TODO: A | B\n#+STARTUP: align\n* A\n|a|b|\n")
         (nodes (org-dft-test--nodes text)))
    (should (equal (org-dft-test--prop (aref nodes 0) ":end") (1+ (length text))))
    (should (equal (org-dft-test--prop (aref nodes 4) ":todo-keyword") "A"))
    (should (equal (org-dft-test--prop (aref (org-dft-test--nodes "* A") 1)
                                      ":todo-keyword") :null))))

;;; export-test.el ends here

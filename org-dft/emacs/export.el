;;; export.el --- Export a full Org parse as JSON -*- lexical-binding: t; -*-
;; SPDX-License-Identifier: GPL-3.0-or-later

(require 'cl-lib)
(require 'org)
(require 'org-element)
(require 'org-inlinetask)

(defconst org-dft--node-types
  (append '(org-data) org-element-all-elements org-element-all-objects))

(defun org-dft--tree (root)
  "Build a JSON-ready node table for ROOT, including syntax in properties."
  (let ((ids (make-hash-table :test #'eq))
        (first-slots (make-hash-table :test #'eq))
        (next-id 0)
        (next-shared 0)
        nodes pending shared)
    (cl-labels
        ((schedule (items mode)
           ;; Push slots in reverse so the stack visits them left to right.
           (cl-loop for i downfrom (1- (length items)) to 0
                    do (push (list items i mode) pending)))
         (register (node)
           (or (gethash node ids)
               (let* ((id next-id)
                      (children (vconcat (org-element-contents node)))
                      (props (org-element-properties-map #'property node 'force))
                      (entry (list :id id :kind (symbol-name (org-element-type node)))))
                 (cl-incf next-id)
                 ;; Register before following :parent cycles.  Empty text has
                 ;; no identity: Emacs shares it even across unrelated titles.
                 (unless (equal node "") (puthash node id ids))
                 (push entry nodes)
                 (nconc entry
                        (when (stringp node) (list :text node))
                        (list :props (cl-map 'vector #'car props)
                              :children children))
                 ;; Property nodes get IDs before children, even when a
                 ;; property like a citation suffix contains another subtree.
                 (schedule children 'child)
                 (setq pending (nconc props pending))
                 id)))
         (property (key val node)
           (list (vector (symbol-name key) val) 1
                 (when (or (memq key '(:caption :parent))
                           (memq key (org-element-property :secondary node)))
                   'syntax)))
         (share (slot)
           ;; On the second use, replace the first inline array with a
           ;; reference.  Later uses can copy that same reference directly.
           (pcase-let* ((`(,out . ,i) slot)
                        (items (aref out i)))
             (when (vectorp items)
               (push items shared)
               (aset out i (list :shared next-shared))
               (cl-incf next-shared))
             (aref out i)))
         (encode (out i mode)
           (let* ((val (aref out i))
                  (slot (and (consp val) (gethash val first-slots))))
             (cond
              ((eq mode 'child) (aset out i (register val)))
              ((null val) (aset out i :null))
              ((or (and (eq mode 'syntax) (stringp val))
                   (memq (car-safe val) org-dft--node-types))
               (aset out i (list :ref (register val))))
              ((or (eq val t) (numberp val) (stringp val)) nil)
              ((symbolp val) (aset out i (list :sym (symbol-name val))))
              (slot (aset out i (share slot)))
              ((proper-list-p val)
               ;; A caption object's :parent can refer back to this array
               ;; while we are still filling it.
               (let ((items (vconcat val)))
                 (aset out i items)
                 (puthash val (cons out i) first-slots)
                 (schedule items mode)))
              ((consp val)
               (let ((pair (vector (car val) (cdr val))))
                 (aset out i (list :cons pair))
                 (schedule pair mode)))
              (t (aset out i (list :opaque (symbol-name (type-of val)))))))))
      (let ((root-id (register root)))
        (while pending (apply #'encode (pop pending)))
        (list :root root-id :nodes (vconcat (nreverse nodes))
              :shared (vconcat (nreverse shared)))))))

(defun org-dft-parse (text)
  "Parse the entire Org document TEXT and return a JSON-ready node table.
Positions are Org's one-based character positions.  Properties are ordered
name/value pairs.  Child IDs and `:ref' index the nodes array.  Repeated
property arrays use `:shared' to index the document's shared array."
  (with-temp-buffer
    (insert (substring-no-properties text))
    (goto-char (point-min))
    ;; Read in-document settings, but don't follow SETUPFILE or edit tables.
    (let ((org-inhibit-startup t)
          (org-element-cache-persistent nil)
          (org-mode-hook nil))
      (cl-letf (((symbol-function 'org-file-contents) #'ignore))
        (org-mode)
        (let ((tree (org-element-parse-buffer)))
          (unless (equal text (buffer-substring-no-properties
                               (point-min) (point-max)))
            (error "Org changed the input during parsing"))
          (org-dft--tree tree))))))

(defun org-dft-export (text)
  "Return the node table for Org document TEXT as a JSON string."
  (decode-coding-string (json-serialize (org-dft-parse text)) 'utf-8-unix))

(provide 'org-dft-export)
;;; export.el ends here

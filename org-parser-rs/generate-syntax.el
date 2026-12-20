;;; Generate syntax.rs range edges in a fresh Org buffer. -*- lexical-binding: t; -*-

(unless (and (equal emacs-version "31.1") (equal (org-version) "9.8.13"))
  (error "Expected Emacs 31.1 and Org 9.8.13, got %s and %s" emacs-version (org-version)))

(defun syntax-edges (start predicate)
  (let ((inside nil) edges)
    (cl-loop for c from start to #x10ffff
             unless (<= #xd800 c #xdfff) do
             (unless (eq inside (and (funcall predicate c) t))
               (push (format "0x%x" c) edges)
               (setq inside (not inside))))
    (string-join (nreverse edges) ", ")))

(let ((file (expand-file-name "src/syntax.rs" (file-name-directory load-file-name))))
  (with-temp-buffer
    (org-mode)
    (insert-file-contents file)
    ;; Only dollar_boundary uses the table for ASCII too.
    (cl-flet ((update (name start predicate)
                (let ((edges (syntax-edges start predicate)))
                  (search-forward (format "const %s_EDGES: &[u32] = &[" name))
                  (delete-region (point) (save-excursion (search-forward "];") (- (point) 2)))
                  (insert edges ","))))
      (update "WORD" 128 (lambda (c) (eq (char-syntax c) ?w)))
      (update "LATIN_WORD" 128 (lambda (c) (not (string-match-p "\\<x" (string c ?x) 1))))
      (update "ALNUM" 128 (lambda (c) (string-match-p "[[:alnum:]]" (string c))))
      (update "DOLLAR_END" 0 (lambda (c) (or (= c ?') (memq (char-syntax c) '(?. ?\s ?\( ?\) ?\"))))))
    (write-region nil nil file))
  (unless (zerop (call-process "rustfmt" nil nil nil "--edition" "2024" file))
    (error "Failed to format %s" file)))

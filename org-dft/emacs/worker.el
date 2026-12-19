;;; worker.el --- Parse Org documents over JSON Lines -*- lexical-binding: t; -*-
;; SPDX-License-Identifier: GPL-3.0-or-later

(require 'org-dft-export "export")

(defun org-dft-worker--reply (line)
  "Return the UTF-8 JSON reply for one request LINE."
  (let ((id :null)
        ;; Org otherwise retains every distinct tag across documents.
        (org-element--string-cache (make-hash-table :test #'equal)))
    (condition-case err
        (let* ((request (json-parse-string line))
               (request-id (gethash "id" request))
               (text (gethash "text" request)))
          (unless (natnump request-id) (error "Expected a non-negative integer id"))
          (setq id request-id)
          (unless (stringp text) (error "Expected a string for text"))
          (json-serialize (list :id id :ok (org-dft-parse text))))
      (error
       (json-serialize
        (list :id id :error (list :kind (symbol-name (car err))
                                  :message (error-message-string err))))))))

(defun org-dft-worker ()
  "Read one {id, text} request per line until EOF, writing {id, ok} or {id, error}."
  (unless (equal (org-version) "9.8.13")
    (message "org-dft requires Org 9.8.13; found Org %s" (org-version))
    (kill-emacs 1))
  (let ((standard-output #'external-debugging-output)
        line)
    ;; Load Org's optional modules before inhibiting prompts during requests.
    (org-load-modules-maybe)
    (while (setq line (condition-case nil (read-string "" nil t)
                        (end-of-file nil)))
      ;; Batch `read-string' treats CR and LF as separate terminators.
      (unless (string-empty-p line)
        (let ((inhibit-interaction t))
          (send-string-to-terminal (concat (org-dft-worker--reply line) "\n")))))))

(provide 'org-dft-worker)
;;; worker.el ends here

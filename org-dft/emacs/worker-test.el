;;; worker-test.el --- Tests for the Org JSONL worker -*- lexical-binding: t; -*-
;; SPDX-License-Identifier: GPL-3.0-or-later

(require 'ert)
(require 'org-dft-worker "worker")

(defun org-dft-test--reply (line)
  (json-parse-string (org-dft-worker--reply line) :object-type 'plist))

(ert-deftest org-dft-worker-returns-the-tree-as-an-object ()
  (let* ((text "* /Café/\r\nBody\0\"\\\n")
         (request (json-serialize (list :id 0 :text text)))
         (tree (json-parse-string (org-dft-export text) :object-type 'plist)))
    (should (equal (org-dft-test--reply request) (list :id 0 :ok tree)))))

(ert-deftest org-dft-worker-recovers-after-errors ()
  (let ((malformed (org-dft-test--reply "{"))
        (invalid (org-dft-test--reply "{\"id\":7,\"text\":42}")))
    (should (eq (plist-get malformed :id) :null))
    (should (plist-get malformed :error))
    (should (= (plist-get invalid :id) 7))
    (should (plist-get invalid :error)))
  (cl-letf (((symbol-function 'org-element-parse-buffer)
             (lambda (&rest _) (error "Bad input:\nλ"))))
    (let ((reply (org-dft-test--reply "{\"id\":8,\"text\":\"* Test\"}")))
      (should (equal reply '(:id 8 :error (:kind "error" :message "Bad input:\nλ"))))))
  (should (plist-get (org-dft-test--reply "{\"id\":9,\"text\":\"\"}") :ok)))

;;; worker-test.el ends here

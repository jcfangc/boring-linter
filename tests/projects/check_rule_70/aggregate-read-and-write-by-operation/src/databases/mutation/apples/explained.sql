-- boring:reason[70] The read locks the target before an application-level mutation.
SELECT id FROM apples FOR UPDATE;

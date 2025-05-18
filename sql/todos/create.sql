INSERT INTO todos (note)
VALUES ($1)
RETURNING id, note
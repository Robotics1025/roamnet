-- FreeRADIUS owns the standard radusergroup table. RoamNet provisions one
-- (username, groupname) membership per subscription; group policies are defined
-- by the RADIUS operator in the usual FreeRADIUS policy files/database tables.
-- Private keys are encrypted by the application before persistence. The
-- ciphertext column includes the AES-GCM nonce prefix.
CREATE TABLE IF NOT EXISTS roamnet_wireguard_peers (
    user_id TEXT PRIMARY KEY,
    peer_public_key TEXT NOT NULL UNIQUE,
    assigned_address INET NOT NULL UNIQUE,
    private_key_ciphertext BYTEA NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

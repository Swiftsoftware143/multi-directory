-- 249 — the DML triggers that record platform/directory-scoped events must write their
-- directory_events rows in SERVICE scope.
--
-- WHY
--   `directory_events` is one of the eleven tenant-scoped tables (RLS, migration 221). The trigger
--   functions `auto_record_directory_event()` (businesses/directories/directory_categories) and
--   `record_review_event()` (reviews) write their rows with a NULL `tenant_id` BY DESIGN — 221 calls
--   these "directory-scoped records ... visible only to service scope":
--
--     USING/WITH CHECK: tenant_id = app.tenant_id  OR  app.service = 'on'
--
--   Under a TENANT-scoped request (app.tenant_id set, app.service = 'off') the NULL-tenant_id INSERT
--   fails the WITH CHECK, and because the trigger runs inside the invoking statement, the whole
--   statement aborts:
--
--     ERROR: new row violates row-level security policy for table "directory_events"
--
--   measured on POST /api/v1/directories/:slug/businesses (kanban t_91d1ea0c): the handler INSERTs
--   the business, the AFTER INSERT trigger's event write aborts it, and the back office cannot add a
--   business at all. `record_review_event()` is the same class and fails the same way.
--
-- FIX
--   Each trigger sets `app.service = 'on'` TRANSACTION-LOCAL (is_local := true) for its event INSERT
--   and restores the prior value immediately after, so the platform record lands in the scope 221
--   already reserves for it, while a multi-statement transaction keeps its tenant scope for every
--   other statement. No schema change; the functions are idempotently re-created.

CREATE OR REPLACE FUNCTION auto_record_directory_event() RETURNS trigger
LANGUAGE plpgsql AS $$
    DECLARE
        v_event_type text;
        v_entity_type text;
        v_entity_id uuid;
        v_directory_id uuid;
        v_data jsonb;
        v_service text;
    BEGIN
        -- A directory that is being deleted cannot own an event about its own deletion.
        IF TG_OP = 'DELETE' AND TG_TABLE_NAME = 'directories' THEN
            RETURN OLD;
        END IF;

        IF TG_OP = 'INSERT' THEN
            v_event_type := TG_TABLE_NAME || '.created';
            v_entity_id := NEW.id;
        ELSIF TG_OP = 'UPDATE' THEN
            v_event_type := TG_TABLE_NAME || '.updated';
            v_entity_id := NEW.id;
        ELSE
            v_event_type := TG_TABLE_NAME || '.deleted';
            v_entity_id := OLD.id;
        END IF;

        IF TG_TABLE_NAME = 'directories' THEN
            v_entity_type := 'directory';
            v_directory_id := v_entity_id;
            v_data := jsonb_build_object(
                'slug', COALESCE(NEW.slug, OLD.slug),
                'name', COALESCE(NEW.name, OLD.name)
            );
        ELSIF TG_TABLE_NAME = 'businesses' THEN
            v_entity_type := 'business';
            v_directory_id := COALESCE(NEW.directory_id, OLD.directory_id);
            v_data := jsonb_build_object('name', COALESCE(NEW.name, OLD.name));
        ELSIF TG_TABLE_NAME = 'directory_categories' THEN
            v_entity_type := 'category';
            v_directory_id := COALESCE(NEW.directory_id, OLD.directory_id);
            v_data := jsonb_build_object('name', COALESCE(NEW.name, OLD.name));
        ELSE
            RETURN COALESCE(NEW, OLD);
        END IF;

        IF v_directory_id IS NULL THEN
            RETURN COALESCE(NEW, OLD);
        END IF;

        -- The event is a platform/directory-scoped record (NULL tenant_id by design). Write it in
        -- SERVICE scope so the tenant_isolation WITH CHECK passes even when the invoking statement
        -- is tenant-scoped; restore the prior scope so the rest of the transaction is untouched.
        v_service := current_setting('app.service', true);
        PERFORM set_config('app.service', 'on', true);

        IF TG_OP = 'DELETE' THEN
            -- Never let bookkeeping abort the delete. Only reached when the owning directory is
            -- itself being removed by the same statement (a cascade), where nobody could receive
            -- the event anyway.
            BEGIN
                INSERT INTO directory_events (event_type, entity_type, entity_id, directory_id, data)
                VALUES (v_event_type, v_entity_type, v_entity_id, v_directory_id, v_data);
            EXCEPTION WHEN foreign_key_violation THEN
                NULL;
            END;
            PERFORM set_config('app.service', COALESCE(v_service, 'off'), true);
            RETURN OLD;
        END IF;

        INSERT INTO directory_events (event_type, entity_type, entity_id, directory_id, data)
        VALUES (v_event_type, v_entity_type, v_entity_id, v_directory_id, v_data);
        PERFORM set_config('app.service', COALESCE(v_service, 'off'), true);

        RETURN NEW;
    END;
$$;

CREATE OR REPLACE FUNCTION record_review_event() RETURNS trigger
LANGUAGE plpgsql AS $$
    DECLARE
        v_event text;
        v_dir   uuid;
        v_service text;
    BEGIN
        v_dir := COALESCE(
            NEW.directory_id,
            (SELECT directory_id FROM businesses WHERE id = NEW.business_id)
        );

        IF TG_OP = 'INSERT' THEN
            v_event := 'reviews.created';
        ELSE
            -- Only a real status transition is an event; every other UPDATE (a reply being saved,
            -- a featured flag) must not wake a subscriber.
            IF NEW.status IS DISTINCT FROM OLD.status AND NEW.status = 'approved' THEN
                v_event := 'reviews.approved';
            ELSIF NEW.status IS DISTINCT FROM OLD.status AND NEW.status = 'rejected' THEN
                v_event := 'reviews.rejected';
            ELSE
                RETURN NEW;
            END IF;
        END IF;

        -- Same RLS consideration as auto_record_directory_event: the review event is a
        -- directory-scoped platform record (NULL tenant_id), so write it in SERVICE scope.
        v_service := current_setting('app.service', true);
        PERFORM set_config('app.service', 'on', true);
        INSERT INTO directory_events (event_type, entity_type, entity_id, directory_id, data)
        VALUES (
            v_event,
            'review',
            NEW.id,
            v_dir,
            jsonb_build_object(
                'business_id', NEW.business_id,
                'rating',      NEW.rating,
                'status',      NEW.status,
                'title',       NEW.title
            )
        );
        PERFORM set_config('app.service', COALESCE(v_service, 'off'), true);
        RETURN NEW;
    END;
$$;

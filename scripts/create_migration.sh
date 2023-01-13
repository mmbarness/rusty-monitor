sea-orm-cli migrate generate $2 -u --database-url postgresql://rusty-monitor:OWyo8PJvquvr@localhost/rusty-monitor-$1
# ex `sh create_migration.sh dev user_preferences`
# idt the database url is actually needed but sea-orm-cli complains about it
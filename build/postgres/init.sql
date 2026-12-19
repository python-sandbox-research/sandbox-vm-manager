\getenv controller_password VM_POSTGRES_PASSWORD
CREATE ROLE vm_controller LOGIN PASSWORD :'controller_password';

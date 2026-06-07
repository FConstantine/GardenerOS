import os
base_address = 0x80400000
step = 0x20000
linker = 'src/linker.ld'

app_id = 0
apps = os.listdir('src/bin')
apps.sort()

for app in apps:
    app = app[:app.find('.')]
    lines = []
    with open(linker, 'r') as f:
        for line in f.readlines():
            line = line.replace(hex(base_address), hex(base_address + step * app_id))
            lines.append(line)
    with open(linker, 'w+') as f:
        f.writelines(lines)
        
    os.system('cargo build --bin %s --release' % app)
    print('[build.py] application %s start with address %s' % (app, hex(base_address + step * app_id)))
    

    lines_restore = []
    with open(linker, 'r') as f:
        for line in f.readlines():
            line = line.replace(hex(base_address + step * app_id), hex(base_address))
            lines_restore.append(line)
    with open(linker, 'w+') as f:
        f.writelines(lines_restore)
    
    app_id += 1
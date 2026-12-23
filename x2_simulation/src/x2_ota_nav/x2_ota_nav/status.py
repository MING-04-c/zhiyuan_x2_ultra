"""Format only fields valid in the current TaskMaster state."""

MAIN = ('IDLE', 'RELOCALIZING', 'MAPPING', 'TOUR', 'RECORDING', 'PILOT')
PHASE = ('NEXT SITE', 'SITE ACTION', 'RETURN', 'TO POI', 'POI ACTION', 'STANDBY')


def status(s):
    mode = MAIN[s.main_state] if s.main_state < len(MAIN) else str(s.main_state)
    sub = {1: ' RUNNING', 2: ' PAUSED'}.get(s.sub_state, '')
    lines = [mode + sub, f'SLAM {s.slam_state}']
    if s.slam_state == 3:
        lines[1] += f'  {s.loc_map_name} ({s.loc_map_id})'
    if s.main_state == 3:
        t = s.fix_line_intro_state
        p = t.fix_line_intro_state
        lines += [f'{t.task_name}  ID {t.task_id}',
                  f'{PHASE[p] if p < len(PHASE) else p}  remaining {t.rest_site_number}']
        if p in (0, 1, 3, 4):
            lines.append(f'Target ID {t.cur_target_id}')
    elif s.main_state == 5:
        t = s.pilot_state
        lines.append(f'{t.intro_task_name}  Target {t.target_name} ({t.target_id})')
    return '\n'.join(lines)

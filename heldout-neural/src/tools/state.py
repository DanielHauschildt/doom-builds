"""Read a state file with the layout of a compiled level: S = State('build/map03', 'file.state'); S['mo_x']"""
import numpy as np


class State:
    def __init__(self, prefix, path):
        self.lay = {}
        for l in open(prefix + '.layout').readlines()[1:]:
            p = l.split()
            self.lay[p[0]] = (int(p[1]), int(p[2]))
        self.S = np.fromfile(path, dtype='<i8')

    def __getitem__(self, name):
        o, c = self.lay[name]
        return self.S[o:o + c]

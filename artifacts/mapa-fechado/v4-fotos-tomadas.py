p='rust/src/game/tools.rs'; s=open(p).read()
views=[("sala-centro-1",-1,-5.5,-10,-5.5),("sala-centro-2",-4,-15.5,-4,-10),("sala-centro-3",-1,-25.5,-10,-28),("sala-centro-5",-3,-45.5,-3,-54),
("sala-centro-6",-5,-61.8,4,-61.8),("sala-leste-1",15,-35.5,25,-33),("sala-leste-2",19,-45.5,19,-54),("sala-leste-3",15,-61.8,25,-66),
("sala-oeste-0",-20,-27,-28,-31),("sala-oeste-2",-20,-50.5,-28,-47),("sala-oeste-3",-24,-62,-28,-67),("sala-ti",-22,-15,-29,-20),
("corredor-principal-sul",7.5,-1.5,7.5,-11),("corredor-principal-meio",7.5,-18,7.5,-30),("corredor-principal-norte",7.5,-64,7.5,-50),
("corredor-oeste-sul",-13.5,-6,-13.5,-19),("corredor-oeste-meio",-13.5,-24,-13.5,-37),("corredor-oeste-norte",-13.5,-64,-13.5,-53),("porta-de-sala",8,-40,6,-45.5)]
for i,(x,z) in enumerate([(7.5,-30.5),(7.5,-68),(7.5,-104),(-13.5,-20),(-14,-115)]):
    views+=[(f"fogo-{i+1}-do-sul",x-0.3,z+3.2,x,z),(f"fogo-{i+1}-do-norte",x+0.3,z-3.2,x,z)]
rows="".join('            ("v4-%s", %.2f_f32, %.2f_f32, %.2f_f32, %.2f_f32),\n'%v for v in views)
body="""    fn closed_v4(&mut self) {
        for (name, fx, fz, tx, tz) in [
"""+rows+"""        ] {
            let from = self.office().grid.nearest_point(v3(fx, 0.0, fz));
            self.pose(from, v3(tx, 1.2, tz), true);
            self.session().hud = Hud::default();
            let o = self.office();
            o.arrived = true;
            o.daniel.pose.at = v3(-60.0, 0.0, -140.0);
            self.game.renderer.settle(&mut self.game.session.office);
            self.save(name);
        }
    }

"""
a="    /// Daniel down the corridor, far enough"; assert a in s
s=s.replace(a,body+a)
a="        shots.far_away();\n"; assert a in s
s=s.replace(a,a+"        shots.closed_v4();\n")
open(p,'w').write(s)

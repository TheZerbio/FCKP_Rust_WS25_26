struct Edge{
    id:u16,
    origin_id:u16,
    target_id:u16,
}

struct Vertex{
    id:u16,
    outgoing:Vec<Edge>
}

struct Graph{
    vertex_vec: Vec<Vertex>,
    next_vex_id: u16,
    next_edge_id: u16
}

impl Vertex{
    fn add_edge(&mut self, target_id:u16, id:u16){
        self.outgoing.push(Edge{id:id,origin_id:self.id,target_id:target_id});
    }
}

impl Graph{
    fn new() -> Graph{
        Graph{vertex_vec:Vec::new(),next_vex_id:0,next_edge_id:0}
    }

    fn add_vertex(&mut self) -> u16{
        self.vertex_vec.push(Vertex{id:self.next_vex_id,outgoing:Vec::new()});
        self.next_vex_id+=1;
        self.next_vex_id-1
    }

    fn remove_vertex(&mut self, id:u16){
        self.vertex_vec.retain(|x| x.id != id);
    }

    fn add_edge(&mut self, id:u16,origin_id:u16,target_id:u16)->Result<u16,&str>{
        let mut src = false;
        let mut dst = false;
        self.vertex_vec.iter().for_each(|v| {
            if(v.id==origin_id){
                src = true;
            }
            if(v.id==target_id){
                dst = true;
            }
        });
        if (src&&dst){
            self.vertex_vec.iter_mut().for_each(|v| {
                if(v.id==origin_id){
                    v.add_edge(target_id, self.next_edge_id)
                }
            });
            self.next_edge_id+=1;
            return Ok(self.next_edge_id-1);
        }
        if(!src){
            return Err("Origin vertex not found");
        }
        if(!dst){
            return Err("Target vertex not found");
        }
        return Err("Something went wrong, no Edge was created");
    }
}

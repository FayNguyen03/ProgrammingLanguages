from os.path import isfile
#Graph Class Definition
class Graph:
    #Constructor
    def __init__(self, adj_matrix):
        self.adj = adj_matrix
        self.num_nodes = len(adj_matrix)
        self.num_edges = sum([sum(adj_matrix[i]) for i in range(self.num_nodes)])
    
    #Representive function
    def __repr__(self) -> str:
        result = ""
        for i in range(self.num_nodes):
            result += "".join(map(str,self.adj[i])) + "\n"
        return result

def build_graph_from_file(file_location) -> Graph:
    #Make sure the file will be closed
    with open(file_location, 'r') as f:
        num_node = 0
        adj_matrix = []
        for line in f:
            #print(line)
            i1 = ord(line[0]) - 65 #converting the character to the ASCII code
            i2 = ord(line[1]) - 65
            for i in [i1 + 1, i2 + 1]:
                if num_node < i:
                    # Add new rows and columns to the adjacency matrix as needed
                    for j in range(num_node):
                        for _ in range(i - num_node):
                            adj_matrix[j].append(0)
                    for _ in range(i - num_node):      
                        adj_matrix.append([0 for _ in range(i)])
                    #print(adj_matrix)
                    num_node = i
            adj_matrix[i1][i2] = 1
        graph = Graph(adj_matrix)
        return graph

def explore(graph: Graph, start_node: int, visited):
    #Set the current node to True in the visited list
    visited[start_node] = True
    for i in range(graph.num_nodes):
        if graph.adj[start_node][i] == 1 and not visited[i]:
            print(str(start_node) + " explore " + str(i))
            explore(graph, i, visited)
            

def main():
    #graph_example = Graph([[ 0, 1, 1, 0 ], [ 1, 0, 0, 1 ], [ 1, 0, 0, 0 ], [ 0, 1, 0, 0 ]])
    #print(graph_example)
    graph_location = input("Input the file location: ")
    if isfile(graph_location):
        graph = build_graph_from_file(graph_location)
        print(graph)
        visited = [False] * graph.num_nodes
        try:
            start_ind = -1
            while start_ind < 0 or start_ind >= graph.num_nodes:
                start_ind = int(input("What node should we start at (0 - " + str(graph.num_nodes - 1) + "):"))
            explore(graph, start_ind, visited)
            result = ",".join(map(str,[i for i in range(graph.num_nodes) if visited[i]]))
            statement = "From node {f} you can visit the following nodes {r}".format(f = start_ind, r = result)
            print(statement)
        except ValueError:
            print("That was no valid number.")
    
    else:
        print("The file does not exist")

if __name__ == "__main__":
    main()
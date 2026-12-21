"use client";

import { useMemo, useState } from "react";
import { AlertCircle, Download, Inbox, MoreHorizontal, Plus, Search, SlidersHorizontal, X } from "lucide-react";
import { toast } from "sonner";
import { useUsers } from "@/hooks/use-api";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { Card, CardContent } from "@/components/ui/card";
import { Avatar, AvatarFallback } from "@/components/ui/avatar";
import { Input } from "@/components/ui/input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Skeleton } from "@/components/ui/skeleton";

const statusVariant = (status: string) => status === "active" ? "secondary" : status === "pending" ? "outline" : "destructive";

export default function UsersPage() {
  const query = useUsers();
  const [search, setSearch] = useState("");
  const [status, setStatus] = useState("all");
  const users = useMemo(() => (query.data ?? []).filter((user) => (user.name.toLowerCase().includes(search.toLowerCase()) || user.email.toLowerCase().includes(search.toLowerCase())) && (status === "all" || user.status === status)), [query.data, search, status]);

  return <div className="animate-in">
    <div className="mb-6 flex flex-wrap items-end justify-between gap-4"><div><h1 className="text-2xl font-semibold tracking-tight">Users</h1><p className="mt-1 text-sm text-muted-foreground">Manage customer accounts, access and data usage.</p></div><div className="flex items-center gap-2"><Button variant="outline" onClick={() => toast.success("User export prepared", { description: "Your filtered user list is ready." })}><Download />Export</Button><Button onClick={() => toast.info("Invite flow", { description: "User invitations are coming soon." })}><Plus />Add user</Button></div></div>
    <div className="mb-4 flex flex-wrap items-center gap-2">
      <div className="relative min-w-[220px] flex-1 sm:max-w-sm"><Search className="absolute left-2.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground" /><Input value={search} onChange={(event) => setSearch(event.target.value)} placeholder="Search name or email..." className="h-9 pl-8 pr-9" />{search && <Button variant="ghost" size="icon-sm" className="absolute right-1 top-1/2 -translate-y-1/2" aria-label="Clear search" onClick={() => setSearch("")}><X /></Button>}</div>
      <div className="flex items-center gap-2"><SlidersHorizontal className="size-4 text-muted-foreground" /><Select value={status} onValueChange={(value) => setStatus(value ?? "all")}><SelectTrigger className="h-9 w-[150px]" aria-label="Filter by status"><SelectValue /></SelectTrigger><SelectContent><SelectItem value="all">All statuses</SelectItem><SelectItem value="active">Active</SelectItem><SelectItem value="pending">Pending</SelectItem><SelectItem value="suspended">Suspended</SelectItem></SelectContent></Select></div>
      <span className="ml-auto text-xs text-muted-foreground">{users.length} users</span>
    </div>
    <Card className="animate-in stagger-1">
      {query.isLoading ? <CardContent className="space-y-3 py-4">{Array.from({ length: 5 }, (_, i) => <Skeleton key={i} className="h-12 w-full" />)}</CardContent> : query.isError ? <CardContent><Alert variant="destructive"><AlertCircle /><AlertTitle>Couldn’t load users</AlertTitle><AlertDescription className="mt-1 flex items-center justify-between gap-3">Check the API connection and try again.<Button variant="outline" size="sm" onClick={() => void query.refetch()}>Try again</Button></AlertDescription></Alert></CardContent> : users.length === 0 ? <CardContent className="flex min-h-52 flex-col items-center justify-center gap-2 text-center"><Inbox className="size-6 text-muted-foreground" /><h2 className="font-medium">No users match</h2><p className="text-sm text-muted-foreground">Try another search or clear the selected status filter.</p></CardContent> : <>
        <CardContent className="p-0"><Table className="min-w-[760px]"><TableHeader><TableRow className="bg-muted/50 hover:bg-muted/50"><TableHead className="pl-4">User</TableHead><TableHead>Status</TableHead><TableHead>Plan</TableHead><TableHead>Data usage</TableHead><TableHead>Joined</TableHead><TableHead className="w-12" /></TableRow></TableHeader><TableBody>{users.map((user) => <TableRow key={user.id}>
          <TableCell className="pl-4"><div className="flex items-center gap-2.5"><Avatar><AvatarFallback className="bg-accent text-accent-foreground">{user.initials}</AvatarFallback></Avatar><span><span className="block font-medium">{user.name}</span><span className="block text-xs text-muted-foreground">{user.email}</span></span></div></TableCell>
          <TableCell><Badge variant={statusVariant(user.status)} className="capitalize">{user.status}</Badge></TableCell><TableCell>{user.plan}</TableCell>
          <TableCell><div className="w-32"><div className="mb-1 flex justify-between text-xs"><span className="font-medium">{user.usage} GB</span><span className="text-muted-foreground">{user.quota} GB</span></div><div className="h-1.5 overflow-hidden rounded-full bg-muted"><div className="h-full rounded-full bg-primary" style={{ width: `${Math.min(100, user.usage / user.quota * 100)}%` }} /></div></div></TableCell>
          <TableCell className="text-muted-foreground">{user.joinedAt}</TableCell><TableCell><DropdownMenu><DropdownMenuTrigger render={<Button variant="ghost" size="icon-sm" aria-label={`Actions for ${user.name}`} />}><MoreHorizontal /></DropdownMenuTrigger><DropdownMenuContent align="end"><DropdownMenuItem onClick={() => toast.info("User details", { description: `${user.name} · ${user.email}` })}>View details</DropdownMenuItem><DropdownMenuItem onClick={() => toast.info("Account action", { description: `Account tools for ${user.name} are coming soon.` })}>Manage account</DropdownMenuItem></DropdownMenuContent></DropdownMenu></TableCell>
        </TableRow>)}</TableBody></Table></CardContent>
        <div className="flex items-center justify-between border-t px-4 py-3 text-xs text-muted-foreground"><span>Showing {users.length} of {query.data?.length ?? 0} users</span><div className="flex gap-1"><Button variant="outline" size="sm" disabled>Previous</Button><Button variant="outline" size="sm" disabled>Next</Button></div></div>
      </>}
    </Card>
  </div>;
}

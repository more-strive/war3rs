
void FUN_6f592140(void)

{
  int *piVar1;
  int iVar2;
  int iVar3;
  int in_ECX;
  undefined4 local_10;
  undefined4 local_c;
  int local_8;
  
  piVar1 = *(int **)(in_ECX + 0x30);
  if (piVar1 == (int *)0x0) {
    piVar1 = (int *)FUN_6f038ae0();
  }
  iVar2 = (**(code **)(*piVar1 + 0xec))();
  local_10 = DAT_6fbe4238;
  local_c = FUN_6f1c3330(iVar2);
  FUN_6f673ae0(0xd0032);
  local_8 = *(undefined4 *)(in_ECX + 0x1a4);
  if ((*(byte *)(piVar1 + 0x17) & 4) != 0) {
    (**(code **)(*piVar1 + 0xec))();
    FUN_6f89cd40();
  }
  local_8 = FUN_6f23db50(local_8,1,1,1);
  if (0 < local_8) {
    iVar3 = FUN_6f1ccf10(piVar1);
    if (iVar3 != 0) {
      FUN_6f3d8ae0(1,0x42c80000);
    }
  }
  local_10 = *(undefined4 *)(in_ECX + 0x198);
  FUN_6f043700(&local_10,0xd01c1,in_ECX,0,0);
  iVar3 = FUN_6f66a830(0,0);
  if (((iVar3 != 0) || (iVar2 == 0xf)) || (iVar2 == 0xd)) {
    if ((piVar1[0x68] & piVar1[0x67]) != 0xffffffff) {
      iVar2 = FUN_6f044150();
      if (iVar2 != 0) {
        *(uint *)(iVar2 + 0x20) = *(uint *)(iVar2 + 0x20) | 8;
      }
    }
    FUN_6f662cc0(0);
  }
  return;
}


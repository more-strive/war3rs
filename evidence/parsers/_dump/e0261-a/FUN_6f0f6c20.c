
int FUN_6f0f6c20(void)

{
  int iVar1;
  uint uVar2;
  int iVar3;
  int in_ECX;
  undefined1 local_10 [4];
  int local_c;
  int local_8;
  
  uVar2 = *(uint *)(in_ECX + 0x60);
  do {
    if ((uVar2 < 2) ||
       (uVar2 = *(uint *)(in_ECX + 0x6c), *(uint *)(in_ECX + 0x6c) = uVar2 + 1,
       *(uint *)(in_ECX + 0x68) <= uVar2)) {
      return -1;
    }
    FUN_6f0f49a0(local_10);
    iVar3 = local_c;
    iVar1 = *(int *)(in_ECX + 0x30) + local_c * 0x24;
    if (*(int *)(iVar1 + 8) == local_8) {
      *(undefined4 *)(iVar1 + 0xc) = 0xffffffff;
      *(undefined4 *)(iVar1 + 0x10) = 0xffffffff;
      *(int *)(iVar1 + 8) = *(int *)(iVar1 + 8) + 1;
      if (local_c == *(int *)(in_ECX + 0x94)) {
        return local_c;
      }
      FUN_6f0f7ec0(local_c);
      if (*(int *)(in_ECX + 0xcc) != 0) {
        *(undefined4 *)(in_ECX + 0xcc) = 0;
        return iVar3;
      }
      FUN_6f0f4350(iVar3);
    }
    uVar2 = *(uint *)(in_ECX + 0x60);
  } while( true );
}


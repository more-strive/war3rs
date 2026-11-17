
uint * FUN_6f1c8450(undefined4 param_1)

{
  uint *puVar1;
  bool bVar2;
  bool bVar3;
  uint uVar4;
  int iVar5;
  int in_ECX;
  int local_18;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8bde89;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  bVar2 = false;
  if (*(int *)(in_ECX + 0x24) != -1) {
    uVar4 = Ordinal_590(param_1,DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
    for (puVar1 = *(uint **)(*(int *)(in_ECX + 0x1c) + 8 + (uVar4 & *(uint *)(in_ECX + 0x24)) * 0xc)
        ; 0 < (int)puVar1;
        puVar1 = *(uint **)(*(int *)(*(int *)(in_ECX + 0x1c) +
                                    (uVar4 & *(uint *)(in_ECX + 0x24)) * 0xc) + 4 + (int)puVar1)) {
      if (*puVar1 == uVar4) {
        FUN_6f1bb540(param_1);
        bVar2 = true;
        local_8 = 0;
        iVar5 = Ordinal_509(puVar1[5],local_18,0x7fffffff);
        bVar3 = true;
        if (iVar5 != 0) goto LAB_6f1c84e4;
      }
      else {
LAB_6f1c84e4:
        bVar3 = false;
      }
      local_8 = 0xffffffff;
      if ((bVar2) && (bVar2 = false, local_18 != 0)) {
        Ordinal_403(local_18,"D:\\BuildServer\\3\\work-git\\warcraft3-repository\\Storm\\H\\stpl.h",
                    0xac8,0);
      }
      if (bVar3) {
        ExceptionList = local_10;
        return puVar1;
      }
    }
  }
  ExceptionList = local_10;
  return (uint *)0x0;
}

